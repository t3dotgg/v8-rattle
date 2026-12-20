// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__get_deleter;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Boolean, Integer, String};
use crate::lib::filesystem::path;
use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::HashNodeCallReaction;
use crate::lib::map::{__map_iterator, ne};
use crate::lib::memory::{
    AllocationGuardFrontendChannelImpl, AllocationGuardFuncData, AllocationGuardI8PairListNodeAllocator,
    AllocationGuardManagedData, AllocationGuardU16, AllocatorDestroyRangeReversePath,
    AllocatorDestroyRangeReverseU32PairU32, AllocatorI32ValueTypeTreeNodeDevToolsSession,
    AllocatorTraitsStringBasicString, AllocatorU16VectorValueTypeTreeNode, AllocatorU32PairU32, ConstUniquePtr,
    SharedPtrEmplaceVtable, SharedPtrEmplaceVtable_2, SharedPtrPointerCardinalityInterface,
    SharedPtrPointerExpectation, SharedPtrPointerVtableCardinalityInterface, SharedPtrPointerVtableExpectation,
    UniquePtrAbstractSocketWriter, UniquePtrAccountingAllocator, UniquePtrActiveSystemPagesTestAddFullBitsetTest,
    UniquePtrActiveSystemPagesTestAddTest, UniquePtrActiveSystemPagesTestAddUnalignedRangeTest,
    UniquePtrActiveSystemPagesTestClearTest, UniquePtrActiveSystemPagesTestReduceFullBitsetTest,
    UniquePtrActiveSystemPagesTestReduceTest, UniquePtrAsyncTask, UniquePtrBasicSlotSetInsertAndLookup1Test,
    UniquePtrBasicSlotSetInsertAndLookup2Test, UniquePtrBasicSlotSetIterateFromHalfwayTest,
    UniquePtrBasicSlotSetIterateTest, UniquePtrBasicSlotSetRemoveRangeTest, UniquePtrBasicSlotSetRemoveTest,
    UniquePtrBytesAndDurationTestClearTest, UniquePtrBytesAndDurationTestEmptyTest,
    UniquePtrBytesAndDurationTestInitialAsAverageTest, UniquePtrBytesAndDurationTestMakeBytesAndDurationTest,
    UniquePtrBytesAndDurationTestMaxSpeedTest, UniquePtrBytesAndDurationTestMinSpeedTest,
    UniquePtrBytesAndDurationTestRingBufferAverageTest, UniquePtrBytesAndDurationTestSelectedDurationTest,
    UniquePtrDeathTestFactory, UniquePtrDispatchResponseTask, UniquePtrExecuteStringTask,
    UniquePtrExecuteWrappedStringTask, UniquePtrExpectation, UniquePtrExpectationTreeNode, UniquePtrFuzzerSupport,
    UniquePtrI32ValueTypeTreeNodeContext, UniquePtrI32ValueTypeTreeNodeDevToolsSession,
    UniquePtrI32ValueTypeTreeNodeU32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor, UniquePtrI8ArrayConst,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
    UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest,
    UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest,
    UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest, UniquePtrInspectable,
    UniquePtrInspectorIsolateData, UniquePtrNodePtrArray, UniquePtrSendMessageTask, UniquePtrSendMessageToBackendTask,
    UniquePtrSetTimeoutTask_2, UniquePtrSetupGlobalTask, UniquePtrSmoothedBytesAndDurationUpdateTest,
    UniquePtrSmoothedBytesAndDurationZeroDeltaTest, UniquePtrStringBasicString, UniquePtrStringBuffer,
    UniquePtrStringBufferImpl, UniquePtrStringHashValueTypeHashNodeTestSuite,
    UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo, UniquePtrStringstream, UniquePtrSyncTask,
    UniquePtrTaskRunnerTask, UniquePtrTaskWrapper, UniquePtrTestInfoPtr, UniquePtrThreadStructUniquePtrTupleFn,
    UniquePtrU16VectorValueTypeTreeNode, UniquePtrUntypedFunctionMockerBase,
    UniquePtrUsizeHashValueTypeHashNodeCallReaction, UniquePtrVoidPtrValueTypeTreeNodeMockObjectState,
    UniquePtrWasmCapiCallbacksTestGCTest, UniquePtrWasmCapiCallbacksTestTrapTest,
    UniquePtrWasmCapiTestCapiFunctionLifetimesTest, UniquePtrWasmCapiTestDirectCallCapiFunctionTest,
    UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest, UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest,
    UniquePtrWasmCapiTestGlobalsTest, UniquePtrWasmCapiTestHostRefTest, UniquePtrWasmCapiTestInstanceFinalizationTest,
    UniquePtrWasmCapiTestMemoryTest, UniquePtrWasmCapiTestMultiReturnTest,
    UniquePtrWasmCapiTestMultiStoresOneThreadTest, UniquePtrWasmCapiTestRecursionTest,
    UniquePtrWasmCapiTestReflectTest, UniquePtrWasmCapiTestRegressionsTest, UniquePtrWasmCapiTestSerializeTest,
    UniquePtrWasmCapiTestStartupErrorsTest, UniquePtrWasmCapiTestTableTest, UniquePtrWasmCapiTestThreadsTest,
    UniquePtrWasmCapiTestTrapsTest, UniquePtrWasmModule, UniquePtrWasmOpcodeHashValueTypeHashNode,
    UniquePtrWasmOpcodeValueTypeTreeNode, UniquePtrWorkListTestClearTest, UniquePtrWorkListTestCreateEmptyTest,
    UniquePtrWorkListTestFlushToGlobalPopSegmentTest, UniquePtrWorkListTestFlushToGlobalPushSegmentTest,
    UniquePtrWorkListTestGlobalUpdateNullTest, UniquePtrWorkListTestGlobalUpdateTest,
    UniquePtrWorkListTestLocalClearTest, UniquePtrWorkListTestLocalPushPopTest,
    UniquePtrWorkListTestLocalPushStaysPrivateTest, UniquePtrWorkListTestMergeGlobalPoolTest,
    UniquePtrWorkListTestMultipleSegmentsStolenTest, UniquePtrWorkListTestSegmentClearTest,
    UniquePtrWorkListTestSegmentCreateTest, UniquePtrWorkListTestSegmentIsEmptyTest,
    UniquePtrWorkListTestSegmentIsFullTest, UniquePtrWorkListTestSegmentPushPopTest,
    UniquePtrWorkListTestSegmentPushTest, UniquePtrWorkListTestSegmentUpdateFalseTest,
    UniquePtrWorkListTestSegmentUpdateTest, UniquePtrWorkListTestSingleSegmentStealTest, UniquePtrWorklistSegment,
    UniquePtrZone, __allocator_destroy, __destruct_n, __shared_weak_count, __temp_value, allocator, allocator_traits,
    construct_at, default_delete, enable_shared_from_this, shared_ptr, shared_ptr_shared_ptr_default_delete,
    unique_ptr, unique_ptr_2,
};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorU32U32, TreeNodeU32I32, TreeNodeU32U32, TreeTreeDeleterU32U32PairAllocator};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairI32ConstDevToolsSession, PairU16VectorConst, __exception_guard_noexceptions, __make_exception_guard, pair,
    piecewise_construct_t,
};
use crate::lib::vector::VectorU16Allocator;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::heap::base::worklist::WorklistSegment;
use crate::src::wasm::c_api::{
    FuncData, FuncDataKind, ManagedData, StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t,
    wasm_frame_t, wasm_functype_t, wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t,
    wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::{AccountingAllocator, AccountingAllocatorVtable};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::sstream::BasicStringstreamVtable;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::{
    FrontendChannelImpl, FrontendChannelImplVtable, SendMessageTask, SendMessageTaskVtable,
};
use crate::test_::inspector::isolate_data::{
    Inspectable, InspectableVtable, InspectorIsolateData, InspectorIsolateDataVtable, IsolateDeleter, SetupGlobalTask,
    SetupGlobalTaskVtable, StringBufferImpl, StringBufferImplVtable,
};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask, TaskRunnerTaskVtable};
use crate::test_::inspector::tasks::{
    AsyncTask, AsyncTaskVtable, DispatchResponseTask, DispatchResponseTaskVtable, ExecuteStringTask,
    ExecuteStringTaskVtable, ExecuteWrappedStringTask, ExecuteWrappedStringTaskVtable, SendMessageToBackendTask,
    SendMessageToBackendTaskVtable, SetTimeoutTask, SetTimeoutTaskVtable, SyncTask, SyncTaskVtable, TaskWrapper,
    TaskWrapperVtable,
};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    CardinalityInterface, CardinalityInterfaceVtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{CallReaction, Expectation};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DeathTestFactoryVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    AbstractSocketWriter, AbstractSocketWriterVtable,
};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType, ImportType,
    Instance, Memory, MemoryType, Module, Ref, Shared, Store, Table, TableType, Trap, ValType, destroyer,
};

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
impl rt::Destroy for AllocationGuardI8PairListNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardI8PairListNodeAllocator) {
        AllocationGuardI8PairListNodeAllocator::destroy(this)
    }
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

impl rt::Destroy for AllocationGuardFuncData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFuncData) { AllocationGuardFuncData::destroy(this) }
}

impl rt::Destroy for AllocationGuardManagedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardManagedData) { AllocationGuardManagedData::destroy(this) }
}

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64_allocator_ref(p1: allocator<f64>, __p: *mut f64) { __construct_at_f64(__p); }
}

impl allocator_traits<allocator<HashNodeCallReaction>> {
    #[inline]
    pub unsafe fn construct_usize___hash_value_type___hash_node_allocator_usize_tuple(
        p1: allocator<HashNodeCallReaction>,
        __p: *mut pair<usize, CallReaction>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const usize>,
        __args_5: tuple_5,
    ) {
        __construct_at_usize_tuple(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_usize___hash_value_type___hash_node_allocator_usize_move_tuple(
        p1: allocator<HashNodeCallReaction>,
        __p: *mut pair<usize, CallReaction>,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut usize>,
        __args_5: tuple_5,
    ) {
        __construct_at_usize_move_tuple(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorI32ValueTypeTreeNodeDevToolsSession> {
    #[inline]
    pub unsafe fn construct_i32___value_type___tree_node_allocator(
        p1: AllocatorI32ValueTypeTreeNodeDevToolsSession,
        __p: *mut PairI32ConstDevToolsSession,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut i32>,
        __args_5: tuple_5,
    ) {
        __construct_at_i32(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorU16VectorValueTypeTreeNode> {
    #[inline]
    pub unsafe fn construct_u16(
        p1: AllocatorU16VectorValueTypeTreeNode,
        __p: *mut PairU16VectorConst,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut VectorU16Allocator>,
        __args_5: tuple_5,
    ) {
        __construct_at_u16(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<EditType>> {
    #[inline]
    pub unsafe fn construct_edit_type(p1: allocator<EditType>, __p: *mut EditType) { __construct_at_edit_type(__p); }
}

impl allocator_traits<allocator<FrontendChannelImpl>> {
    #[inline]
    pub unsafe fn destroy_frontend_channel_impl(p1: allocator<FrontendChannelImpl>, __p: *mut FrontendChannelImpl) {
        __destroy_at(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_ofstream(
    __location: *mut basic_ofstream,
    __s: *const i8,
    __mode: u32,
) -> *mut basic_ofstream {
    basic_ofstream::construct_with_s(__location, __s, __mode);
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
pub unsafe fn __construct_at_u32(
    __location: *mut basic_ofstream,
    __args: *const i8,
    __args_3: u32,
) -> *mut basic_ofstream {
    construct_at_ofstream(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i32(
    __location: *mut PairI32ConstDevToolsSession,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut i32>,
    __args_4: tuple_5,
) -> *mut PairI32ConstDevToolsSession {
    construct_at::<PairI32ConstDevToolsSession>(
        __location,
        PairI32ConstDevToolsSession::with_pc_i32_move(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_u16(
    __location: *mut PairU16VectorConst,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut VectorU16Allocator>,
    __args_4: tuple_5,
) -> *mut PairU16VectorConst {
    construct_at::<PairU16VectorConst>(__location, PairU16VectorConst::with_pc_u16(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_usize_tuple(
    __location: *mut pair<usize, CallReaction>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const usize>,
    __args_4: tuple_5,
) -> *mut pair<usize, CallReaction> {
    construct_at::<pair<usize, CallReaction>>(
        __location,
        pair::<usize, CallReaction>::with_pc_usize(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_move_tuple(
    __location: *mut pair<usize, CallReaction>,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut usize>,
    __args_4: tuple_5,
) -> *mut pair<usize, CallReaction> {
    construct_at::<pair<usize, CallReaction>>(
        __location,
        pair::<usize, CallReaction>::with_pc_usize_move(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_wasm_value(
    __location: *mut pair<WasmValue, WasmValue>,
    __args: *mut WasmValue,
    __args_3: *mut WasmValue,
) -> *mut pair<WasmValue, WasmValue> {
    construct_at::<pair<WasmValue, WasmValue>>(__location, pair::<WasmValue, WasmValue>::with_u1_8(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_edit_type(__location: *mut EditType) -> *mut EditType {
    construct_at::<EditType>(__location, EditType::Match)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: *mut FrontendChannelImpl) {
    ((**(__loc as *const *const FrontendChannelImplVtable)).destroy)(__loc);
}

impl SharedPtrPointerCardinalityInterface {
    #[inline]
    pub unsafe fn new(
        __p: *const CardinalityInterface,
        __d: shared_ptr_shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
        __a: allocator<CardinalityInterface>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_CARDINALITY_INTERFACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_cardinality_interface(this: *mut Self) {
        default_delete::<CardinalityInterface> { _empty: 0, _of: std::marker::PhantomData }
            .call_cardinality_interface((*this).__ptr);
    }
}

impl SharedPtrPointerExpectation {
    #[inline]
    pub unsafe fn new(
        __p: *mut Expectation,
        __d: shared_ptr_shared_ptr_default_delete<Expectation, Expectation>,
        __a: allocator<Expectation>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_EXPECTATION_VTABLE.0.0.slots as *const rt::Table;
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
    SharedPtrPointerCardinalityInterface::__on_zero_shared_cardinality_interface(p0)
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
    SharedPtrPointerExpectation::__on_zero_shared::<()>(p0)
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

impl SharedPtrEmplaceVtable<FrontendChannelImpl> {
    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        __a: allocator<FrontendChannelImpl>,
        __args: *mut TaskRunner,
        __args_3: i32,
        __args_4: *mut Isolate,
        __args_5: Local<Function>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_FRONTEND_CHANNEL_IMPL_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FrontendChannelImpl>>::construct_0_allocator_ref::<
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
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_frontend_channel_impl(this: *mut Self) {
        allocator_traits::<allocator<FrontendChannelImpl>>::destroy_frontend_channel_impl(
            allocator::<FrontendChannelImpl> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<FuncData> {
    #[inline]
    pub unsafe fn construct_func_type(
        this: *mut Self,
        __a: allocator<FuncData>,
        __args: *mut Store,
        __args_3: *const FuncType,
        __args_4: FuncDataKind,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_FUNC_DATA_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FuncData>>::construct_ref_9::<
            allocator<FuncData>,
            FuncData,
            *mut Store,
            *const FuncType,
            FuncDataKind,
        >(
            allocator::<FuncData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl SharedPtrEmplaceVtable<ManagedData> {
    #[inline]
    pub unsafe fn construct_fn_ref(
        this: *mut Self,
        __a: allocator<ManagedData>,
        __args: *mut rt::c_void,
        __args_3: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_MANAGED_DATA_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ManagedData>>::construct_ptr_ref::<
            allocator<ManagedData>,
            ManagedData,
            *mut rt::c_void,
            Option<unsafe fn(*mut rt::c_void)>,
        >(
            allocator::<ManagedData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_frontend_channel_impl_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<FrontendChannelImpl>,
) {
    SharedPtrEmplaceVtable::<FrontendChannelImpl>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_frontend_channel_impl_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<FrontendChannelImpl>,
) {
    SharedPtrEmplaceVtable::<FrontendChannelImpl>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_frontend_channel_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<FrontendChannelImpl>,
) {
    SharedPtrEmplaceVtable::<FrontendChannelImpl>::__on_zero_shared_frontend_channel_impl(p0)
}
unsafe extern "C" fn shared_ptr_emplace_frontend_channel_impl_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<FrontendChannelImpl>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_frontend_channel_impl_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<FrontendChannelImpl>,
) {
    SharedPtrEmplaceVtable::<FrontendChannelImpl>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FRONTEND_CHANNEL_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<FrontendChannelImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<FrontendChannelImpl> {
        destroy: shared_ptr_emplace_frontend_channel_impl_vtable_destroy,
        delete: shared_ptr_emplace_frontend_channel_impl_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_frontend_channel_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_frontend_channel_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_frontend_channel_impl_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_func_data_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<FuncData>) {
    SharedPtrEmplaceVtable::<FuncData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable_delete(p0: *mut SharedPtrEmplaceVtable<FuncData>) {
    SharedPtrEmplaceVtable::<FuncData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<FuncData>) {
    SharedPtrEmplaceVtable::<FuncData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<FuncData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_func_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<FuncData>,
) {
    SharedPtrEmplaceVtable::<FuncData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FUNC_DATA_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<FuncData>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<FuncData> {
            destroy: shared_ptr_emplace_func_data_vtable_destroy,
            delete: shared_ptr_emplace_func_data_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_func_data_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_func_data_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_func_data_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<ManagedData>) {
    SharedPtrEmplaceVtable::<ManagedData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable_delete(p0: *mut SharedPtrEmplaceVtable<ManagedData>) {
    SharedPtrEmplaceVtable::<ManagedData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<ManagedData>,
) {
    SharedPtrEmplaceVtable::<ManagedData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<ManagedData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_managed_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<ManagedData>,
) {
    SharedPtrEmplaceVtable::<ManagedData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_MANAGED_DATA_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<ManagedData>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<ManagedData> {
            destroy: shared_ptr_emplace_managed_data_vtable_destroy,
            delete: shared_ptr_emplace_managed_data_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_managed_data_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_managed_data_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_managed_data_vtable___on_zero_shared_weak,
        },
    },));

impl shared_ptr<FrontendChannelImpl> {
    #[inline]
    pub unsafe fn __create_with_control_block_frontend_channel_impl(
        __p: *mut FrontendChannelImpl,
        __cntrl: *mut SharedPtrEmplaceVtable<FrontendChannelImpl>,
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
//

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<FrontendChannelImpl>,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local<Function>,
) -> shared_ptr<FrontendChannelImpl> {
    rt::object!(guard = AllocationGuardFrontendChannelImpl::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<FrontendChannelImpl>::construct_i32(
        AllocationGuardFrontendChannelImpl::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = AllocationGuardFrontendChannelImpl::__release_ptr(guard);
    <shared_ptr<FrontendChannelImpl>>::__create_with_control_block_frontend_channel_impl(
        SharedPtrEmplaceVtable::<FrontendChannelImpl>::__get_elem(control_block),
        control_block,
    )
}

impl __temp_value<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_string_2(
        this: *mut Self,
        __alloc: *mut allocator<basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) {
        (*this).__a = __alloc;
        AllocatorTraitsStringBasicString::construct_string_string::<*mut basic_string<i8>>(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_path(
    __alloc: *mut allocator<path>,
    mut __first1: *const path,
    __last1: *const path,
    mut __first2: *mut path,
) -> *mut path {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReversePath>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReversePath>,
        AllocatorDestroyRangeReversePath,
    >(&raw mut guard, AllocatorDestroyRangeReversePath::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<path>>::construct_path::<*const path>(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReversePath>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_u32(
    __alloc: *mut AllocatorU32PairU32,
    mut __first1: __map_iterator<TreeIteratorU32U32>,
    __last1: __map_iterator<TreeIteratorU32U32>,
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
        allocator_traits::<AllocatorU32PairU32>::construct_pair::<u32>(
            *__alloc,
            __first2,
            *__map_iterator::<TreeIteratorU32U32>::deref(&raw const __first1),
        );
        __map_iterator::<TreeIteratorU32U32>::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU32PairU32>::__complete(&raw mut guard);
    __first2
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate(
    __alloc: *mut allocator<path>,
    __first: *mut path,
    __last: *mut path,
    mut __result: *mut path,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReversePath>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReversePath>,
            AllocatorDestroyRangeReversePath,
        >(
            &raw mut guard, AllocatorDestroyRangeReversePath::new(__alloc, &raw mut destruct_first, &raw mut __result)
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<path>>::construct_path::<*mut path>(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReversePath>::__complete(&raw mut guard);
        __allocator_destroy::<path, ()>(__alloc, __first, __last);
    }
}

impl default_delete<AsyncTask> {
    #[inline]
    pub unsafe fn call_async_task(self, __ptr: *mut AsyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DispatchResponseTask> {
    #[inline]
    pub unsafe fn call_dispatch_response_task(self, __ptr: *mut DispatchResponseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DispatchResponseTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SyncTask> {
    #[inline]
    pub unsafe fn call_sync_task(self, __ptr: *mut SyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SyncTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TaskWrapper> {
    #[inline]
    pub unsafe fn call_task_wrapper(self, __ptr: *mut TaskWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CardinalityInterface> {
    #[inline]
    pub unsafe fn call_cardinality_interface(self, __ptr: *const CardinalityInterface) {
        if !(__ptr as *mut CardinalityInterface).is_null() {
            ((**(__ptr as *const *const CardinalityInterfaceVtable)).delete)(__ptr as *mut CardinalityInterface);
        }
    }
}

impl default_delete<basic_stringstream> {
    #[inline]
    pub unsafe fn call_stringstream(self, __ptr: *mut basic_stringstream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BasicStringstreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeathTestFactory> {
    #[inline]
    pub unsafe fn call_death_test_factory(self, __ptr: *mut DeathTestFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeathTestFactoryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AbstractSocketWriter> {
    #[inline]
    pub unsafe fn call_abstract_socket_writer(self, __ptr: *mut AbstractSocketWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractSocketWriterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Inspectable> {
    #[inline]
    pub unsafe fn call_inspectable(self, __ptr: *mut Inspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBufferImpl> {
    #[inline]
    pub unsafe fn call_string_buffer_impl(self, __ptr: *mut StringBufferImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AccountingAllocator> {
    #[inline]
    pub unsafe fn call_accounting_allocator(self, __ptr: *mut AccountingAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AccountingAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExecuteStringTask> {
    #[inline]
    pub unsafe fn call_execute_string_task(self, __ptr: *mut ExecuteStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteStringTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExecuteWrappedStringTask> {
    #[inline]
    pub unsafe fn call_execute_wrapped_string_task(self, __ptr: *mut ExecuteWrappedStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteWrappedStringTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SendMessageTask> {
    #[inline]
    pub unsafe fn call_send_message_task(self, __ptr: *mut SendMessageTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SendMessageTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SetupGlobalTask> {
    #[inline]
    pub unsafe fn call_setup_global_task(self, __ptr: *mut SetupGlobalTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SetupGlobalTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InspectorIsolateData> {
    #[inline]
    pub unsafe fn call_inspector_isolate_data(self, __ptr: *mut InspectorIsolateData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectorIsolateDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SendMessageToBackendTask> {
    #[inline]
    pub unsafe fn call_send_message_to_backend_task(self, __ptr: *mut SendMessageToBackendTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SendMessageToBackendTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SetTimeoutTask> {
    #[inline]
    pub unsafe fn call_set_timeout_task(self, __ptr: *mut SetTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SetTimeoutTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TaskRunnerTask> {
    #[inline]
    pub unsafe fn call_task_runner_task(self, __ptr: *mut TaskRunnerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskRunnerTaskVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrWorklistSegment {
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

impl ConstUniquePtr<basic_string<i8>> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }
}

impl UniquePtrAsyncTask {
    #[inline]
    pub unsafe fn reset_async_task(this: *mut Self, __p: *mut AsyncTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncTask> { _empty: 0, _of: std::marker::PhantomData }.call_async_task(tmp);
        }
    }
}

impl UniquePtrDispatchResponseTask {
    #[inline]
    pub unsafe fn reset_dispatch_response_task(this: *mut Self, __p: *mut DispatchResponseTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DispatchResponseTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_dispatch_response_task(tmp);
        }
    }
}

impl UniquePtrSyncTask {
    #[inline]
    pub unsafe fn reset_sync_task(this: *mut Self, __p: *mut SyncTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SyncTask> { _empty: 0, _of: std::marker::PhantomData }.call_sync_task(tmp);
        }
    }
}

impl UniquePtrTaskWrapper {
    #[inline]
    pub unsafe fn reset_task_wrapper(this: *mut Self, __p: *mut TaskWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TaskWrapper> { _empty: 0, _of: std::marker::PhantomData }.call_task_wrapper(tmp);
        }
    }
}

impl ConstUniquePtr<CardinalityInterface> {
    #[inline]
    pub unsafe fn reset_cardinality_interface(this: *mut Self, __p: *const CardinalityInterface) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CardinalityInterface> { _empty: 0, _of: std::marker::PhantomData }
                .call_cardinality_interface(tmp);
        }
    }
}

impl UniquePtrStringstream {
    #[inline]
    pub unsafe fn reset_stringstream(this: *mut Self, __p: *mut basic_stringstream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<basic_stringstream> { _empty: 0, _of: std::marker::PhantomData }.call_stringstream(tmp);
        }
    }
}

impl UniquePtrDeathTestFactory {
    #[inline]
    pub unsafe fn reset_death_test_factory(this: *mut Self, __p: *mut DeathTestFactory) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DeathTestFactory> { _empty: 0, _of: std::marker::PhantomData }
                .call_death_test_factory(tmp);
        }
    }
}

impl UniquePtrAbstractSocketWriter {
    #[inline]
    pub unsafe fn reset_abstract_socket_writer(this: *mut Self, __p: *mut AbstractSocketWriter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AbstractSocketWriter> { _empty: 0, _of: std::marker::PhantomData }
                .call_abstract_socket_writer(tmp);
        }
    }
}

impl unique_ptr<Isolate, IsolateDeleter> {
    #[inline]
    pub unsafe fn reset_isolate(this: *mut Self, __p: *mut Isolate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            IsolateDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl UniquePtrInspectable {
    #[inline]
    pub unsafe fn reset_inspectable(this: *mut Self, __p: *mut Inspectable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Inspectable> { _empty: 0, _of: std::marker::PhantomData }.call_inspectable(tmp);
        }
    }
}

impl UniquePtrStringBufferImpl {
    #[inline]
    pub unsafe fn reset_string_buffer_impl(this: *mut Self, __p: *mut StringBufferImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBufferImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_string_buffer_impl(tmp);
        }
    }
}

impl UniquePtrAccountingAllocator {
    #[inline]
    pub unsafe fn reset_accounting_allocator(this: *mut Self, __p: *mut AccountingAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AccountingAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_accounting_allocator(tmp);
        }
    }
}

impl UniquePtrExecuteStringTask {
    #[inline]
    pub unsafe fn reset_execute_string_task(this: *mut Self, __p: *mut ExecuteStringTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExecuteStringTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_execute_string_task(tmp);
        }
    }
}

impl UniquePtrExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn reset_execute_wrapped_string_task(this: *mut Self, __p: *mut ExecuteWrappedStringTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExecuteWrappedStringTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_execute_wrapped_string_task(tmp);
        }
    }
}

impl UniquePtrSendMessageTask {
    #[inline]
    pub unsafe fn reset_send_message_task(this: *mut Self, __p: *mut SendMessageTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SendMessageTask> { _empty: 0, _of: std::marker::PhantomData }.call_send_message_task(tmp);
        }
    }
}

impl UniquePtrInspectorIsolateData {
    #[inline]
    pub unsafe fn reset_inspector_isolate_data(this: *mut Self, __p: *mut InspectorIsolateData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InspectorIsolateData> { _empty: 0, _of: std::marker::PhantomData }
                .call_inspector_isolate_data(tmp);
        }
    }
}

impl UniquePtrSetupGlobalTask {
    #[inline]
    pub unsafe fn reset_setup_global_task(this: *mut Self, __p: *mut SetupGlobalTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SetupGlobalTask> { _empty: 0, _of: std::marker::PhantomData }.call_setup_global_task(tmp);
        }
    }
}

impl UniquePtrSendMessageToBackendTask {
    #[inline]
    pub unsafe fn reset_send_message_to_backend_task(this: *mut Self, __p: *mut SendMessageToBackendTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SendMessageToBackendTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_send_message_to_backend_task(tmp);
        }
    }
}

impl UniquePtrSetTimeoutTask_2 {
    #[inline]
    pub unsafe fn reset_set_timeout_task(this: *mut Self, __p: *mut SetTimeoutTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SetTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }.call_set_timeout_task(tmp);
        }
    }
}

impl UniquePtrTaskRunnerTask {
    #[inline]
    pub unsafe fn reset_task_runner_task(this: *mut Self, __p: *mut TaskRunnerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TaskRunnerTask> { _empty: 0, _of: std::marker::PhantomData }.call_task_runner_task(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrAsyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncTask) { UniquePtrAsyncTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDispatchResponseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDispatchResponseTask) {
        UniquePtrDispatchResponseTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSyncTask) { UniquePtrSyncTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTaskWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskWrapper) { UniquePtrTaskWrapper::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for ConstUniquePtr<CardinalityInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstUniquePtr<CardinalityInterface>) {
        ConstUniquePtr::<CardinalityInterface>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrWorklistSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorklistSegment) { UniquePtrWorklistSegment::destroy_worklist_segment(this) }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeTestSuite {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeTestSuite) {
        UniquePtrStringHashValueTypeHashNodeTestSuite::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeCallReaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeCallReaction) {
        UniquePtrUsizeHashValueTypeHashNodeCallReaction::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmOpcodeHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmOpcodeHashValueTypeHashNode) {
        UniquePtrWasmOpcodeHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrValueTypeTreeNodeMockObjectState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrValueTypeTreeNodeMockObjectState) {
        UniquePtrVoidPtrValueTypeTreeNodeMockObjectState::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeDevToolsSession {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeDevToolsSession) {
        UniquePtrI32ValueTypeTreeNodeDevToolsSession::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeContext) {
        UniquePtrI32ValueTypeTreeNodeContext::destroy_18(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeU32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeU32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrI32ValueTypeTreeNodeU32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo) {
        UniquePtrStringValueTypeTreeNodeTypeParameterizedTestSuiteInfo::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrU16VectorValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16VectorValueTypeTreeNode) {
        UniquePtrU16VectorValueTypeTreeNode::destroy_15(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeU32U32, TreeTreeDeleterU32U32PairAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeU32U32, TreeTreeDeleterU32U32PairAllocator>) {
        <unique_ptr_2<TreeNodeU32U32, TreeTreeDeleterU32U32PairAllocator>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmOpcodeValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmOpcodeValueTypeTreeNode) {
        UniquePtrWasmOpcodeValueTypeTreeNode::destroy::<TreeNodeU32I32>(this)
    }
}

impl rt::Destroy for UniquePtrExpectationTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpectationTreeNode) { UniquePtrExpectationTreeNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrUntypedFunctionMockerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUntypedFunctionMockerBase) {
        UniquePtrUntypedFunctionMockerBase::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringBasicString) { UniquePtrStringBasicString::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrThreadStructUniquePtrTupleFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadStructUniquePtrTupleFn) {
        UniquePtrThreadStructUniquePtrTupleFn::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrExpectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpectation) { UniquePtrExpectation::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<*mut TestInfo, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut TestInfo, *mut __destruct_n>) {
        <unique_ptr_2<*mut TestInfo, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrTestInfoPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTestInfoPtr) { UniquePtrTestInfoPtr::destroy::<()>(this) }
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

impl rt::Destroy for UniquePtrWasmCapiCallbacksTestGCTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiCallbacksTestGCTest) {
        UniquePtrWasmCapiCallbacksTestGCTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiCallbacksTestTrapTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiCallbacksTestTrapTest) {
        UniquePtrWasmCapiCallbacksTestTrapTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestCapiFunctionLifetimesTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestCapiFunctionLifetimesTest) {
        UniquePtrWasmCapiTestCapiFunctionLifetimesTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest) {
        UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestDirectCallCapiFunctionTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestDirectCallCapiFunctionTest) {
        UniquePtrWasmCapiTestDirectCallCapiFunctionTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest) {
        UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestGlobalsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestGlobalsTest) {
        UniquePtrWasmCapiTestGlobalsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestHostRefTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestHostRefTest) {
        UniquePtrWasmCapiTestHostRefTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestInstanceFinalizationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestInstanceFinalizationTest) {
        UniquePtrWasmCapiTestInstanceFinalizationTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMemoryTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMemoryTest) {
        UniquePtrWasmCapiTestMemoryTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMultiReturnTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMultiReturnTest) {
        UniquePtrWasmCapiTestMultiReturnTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMultiStoresOneThreadTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMultiStoresOneThreadTest) {
        UniquePtrWasmCapiTestMultiStoresOneThreadTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestRecursionTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestRecursionTest) {
        UniquePtrWasmCapiTestRecursionTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestReflectTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestReflectTest) {
        UniquePtrWasmCapiTestReflectTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestRegressionsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestRegressionsTest) {
        UniquePtrWasmCapiTestRegressionsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestSerializeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestSerializeTest) {
        UniquePtrWasmCapiTestSerializeTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestStartupErrorsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestStartupErrorsTest) {
        UniquePtrWasmCapiTestStartupErrorsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestTableTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestTableTest) {
        UniquePtrWasmCapiTestTableTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestThreadsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestThreadsTest) {
        UniquePtrWasmCapiTestThreadsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestTrapsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestTrapsTest) {
        UniquePtrWasmCapiTestTrapsTest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInspectable) { UniquePtrInspectable::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStringBufferImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringBufferImpl) { UniquePtrStringBufferImpl::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExecuteStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExecuteStringTask) { UniquePtrExecuteStringTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExecuteWrappedStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExecuteWrappedStringTask) {
        UniquePtrExecuteWrappedStringTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSendMessageTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSendMessageTask) { UniquePtrSendMessageTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSendMessageToBackendTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSendMessageToBackendTask) {
        UniquePtrSendMessageToBackendTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSetTimeoutTask_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSetTimeoutTask_2) { UniquePtrSetTimeoutTask_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTaskRunnerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskRunnerTask) { UniquePtrTaskRunnerTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModule) { UniquePtrWasmModule::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrFuzzerSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFuzzerSupport) { UniquePtrFuzzerSupport::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr<Config, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Config, destroyer>) {
        unique_ptr::<Config, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Engine, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Engine, destroyer>) {
        unique_ptr::<Engine, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExportType, destroyer>) {
        unique_ptr::<ExportType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Extern, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Extern, destroyer>) {
        unique_ptr::<Extern, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternType, destroyer>) {
        unique_ptr::<ExternType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Foreign, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Foreign, destroyer>) {
        unique_ptr::<Foreign, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Frame, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Frame, destroyer>) {
        unique_ptr::<Frame, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Func, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Func, destroyer>) {
        unique_ptr::<Func, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FuncType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FuncType, destroyer>) {
        unique_ptr::<FuncType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Global, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Global, destroyer>) {
        unique_ptr::<Global, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GlobalType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalType, destroyer>) {
        unique_ptr::<GlobalType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ImportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ImportType, destroyer>) {
        unique_ptr::<ImportType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Instance, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Instance, destroyer>) {
        unique_ptr::<Instance, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Memory, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Memory, destroyer>) {
        unique_ptr::<Memory, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MemoryType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MemoryType, destroyer>) {
        unique_ptr::<MemoryType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Module, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Module, destroyer>) {
        unique_ptr::<Module, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Ref, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Ref, destroyer>) {
        unique_ptr::<Ref, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Shared, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Shared, destroyer>) {
        unique_ptr::<Shared, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Store, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Store, destroyer>) {
        unique_ptr::<Store, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StoreImpl, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StoreImpl, destroyer>) {
        unique_ptr::<StoreImpl, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Table, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Table, destroyer>) {
        unique_ptr::<Table, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TableType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TableType, destroyer>) {
        unique_ptr::<TableType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Trap, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Trap, destroyer>) {
        unique_ptr::<Trap, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ValType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValType, destroyer>) {
        unique_ptr::<ValType, destroyer>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_config_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_config_t, destroyer>) {
        unique_ptr::<wasm_config_t, destroyer>::destroy_9::<Config>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_exporttype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_exporttype_t, destroyer>) {
        unique_ptr::<wasm_exporttype_t, destroyer>::destroy_9::<ExportType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_extern_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_extern_t, destroyer>) {
        unique_ptr::<wasm_extern_t, destroyer>::destroy_9::<Extern>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_externtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_externtype_t, destroyer>) {
        unique_ptr::<wasm_externtype_t, destroyer>::destroy_9::<ExternType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_frame_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_frame_t, destroyer>) {
        unique_ptr::<wasm_frame_t, destroyer>::destroy_9::<Frame>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_functype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_functype_t, destroyer>) {
        unique_ptr::<wasm_functype_t, destroyer>::destroy_9::<FuncType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_globaltype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_globaltype_t, destroyer>) {
        unique_ptr::<wasm_globaltype_t, destroyer>::destroy_9::<GlobalType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_importtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_importtype_t, destroyer>) {
        unique_ptr::<wasm_importtype_t, destroyer>::destroy_9::<ImportType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_memorytype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_memorytype_t, destroyer>) {
        unique_ptr::<wasm_memorytype_t, destroyer>::destroy_9::<MemoryType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_ref_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_ref_t, destroyer>) {
        unique_ptr::<wasm_ref_t, destroyer>::destroy_9::<Ref>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_tabletype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_tabletype_t, destroyer>) {
        unique_ptr::<wasm_tabletype_t, destroyer>::destroy_9::<TableType>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_trap_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_trap_t, destroyer>) {
        unique_ptr::<wasm_trap_t, destroyer>::destroy_9::<Trap>(this)
    }
}

impl rt::Destroy for unique_ptr<wasm_valtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<wasm_valtype_t, destroyer>) {
        unique_ptr::<wasm_valtype_t, destroyer>::destroy_9::<ValType>(this)
    }
}

impl UniquePtrI8ArrayConst {
    #[inline]
    pub unsafe fn to_bool_i8(self) -> bool { !self.__ptr.is_null() }
}

impl rt::Destroy for UniquePtrNodePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrArray) { UniquePtrNodePtrArray::destroy(this) }
}

#[inline]
pub unsafe fn eq_i8(__x: UniquePtrI8ArrayConst, p2: *mut rt::c_void) -> bool { !__x.to_bool_i8() }

#[inline]
pub unsafe fn eq_string(__x: ConstUniquePtr<basic_string<i8>>, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_sync_task(
    __args: *mut Semaphore,
    __args_2: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
) -> UniquePtrSyncTask {
    UniquePtrSyncTask::with_p(rt::new_at(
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
    __args_3: *mut UniquePtrDispatchResponseTask,
) -> UniquePtrTaskWrapper {
    UniquePtrTaskWrapper::with_p(rt::new_at(
        rt::operator_new(size_of::<TaskWrapper>()) as *mut TaskWrapper,
        TaskWrapper::new(
            &mut rt::scoped(function::<*const __policy_storage, *mut InspectorIsolateData>::new_move(__args)).0,
            *__args_2,
            UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrDispatchResponseTask, DispatchResponseTask>(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_isolate_string_buffer_impl(
    isolate: *mut Isolate,
    string: Local<String>,
) -> UniquePtrStringBufferImpl {
    let p = rt::operator_new(size_of::<StringBufferImpl>()) as *mut StringBufferImpl;
    StringBufferImpl::construct(p, isolate, string);
    UniquePtrStringBufferImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_execute_string_task_string(
    expression: *const basic_string<i8>,
    context_group_id: i32,
) -> UniquePtrExecuteStringTask {
    let p = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::construct(p, expression, context_group_id);
    UniquePtrExecuteStringTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_execute_string_task_isolate(
    isolate: *mut Isolate,
    context_group_id: i32,
    expression: *const VectorU16Allocator,
    name: Local<String>,
    line_offset: Local<Integer>,
    column_offset: Local<Integer>,
    is_module: Local<Boolean>,
    evaluate: bool,
) -> UniquePtrExecuteStringTask {
    let p = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::construct_with_isolate(
        p,
        isolate,
        context_group_id,
        expression,
        name,
        line_offset,
        column_offset,
        is_module,
        evaluate,
    );
    UniquePtrExecuteStringTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_execute_wrapped_string_task(
    isolate: *mut Isolate,
    context_group_id: i32,
    expression: *const VectorU16Allocator,
    name: Local<String>,
) -> UniquePtrExecuteWrappedStringTask {
    let p = rt::operator_new(size_of::<ExecuteWrappedStringTask>()) as *mut ExecuteWrappedStringTask;
    ExecuteWrappedStringTask::construct(p, isolate, context_group_id, expression, name);
    UniquePtrExecuteWrappedStringTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_send_message_task(
    __args: *mut shared_ptr<FrontendChannelImpl>,
    __args_2: *mut UniquePtrStringBuffer,
) -> UniquePtrSendMessageTask {
    UniquePtrSendMessageTask::with_p(rt::new_at(
        rt::operator_new(size_of::<SendMessageTask>()) as *mut SendMessageTask,
        SendMessageTask::new(
            <shared_ptr<FrontendChannelImpl>>::new_move(__args),
            UniquePtrStringBuffer::new_move(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_isolate_send_message_to_backend_task(
    session_id: i32,
    message: *const VectorU16Allocator,
) -> UniquePtrSendMessageToBackendTask {
    let p = rt::operator_new(size_of::<SendMessageToBackendTask>()) as *mut SendMessageToBackendTask;
    SendMessageToBackendTask::construct(p, session_id, message);
    UniquePtrSendMessageToBackendTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_zone(allocator: *mut AccountingAllocator, name: *const i8) -> UniquePtrZone {
    let p = rt::operator_new(size_of::<Zone>()) as *mut Zone;
    Zone::construct(p, allocator, name);
    UniquePtrZone::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_fuzzer_support(argc: *mut i32, argv: *mut *mut *mut i8) -> UniquePtrFuzzerSupport {
    let p = rt::operator_new(size_of::<FuzzerSupport>()) as *mut FuzzerSupport;
    FuzzerSupport::construct(p, argc, argv);
    UniquePtrFuzzerSupport::with_p(p)
}
