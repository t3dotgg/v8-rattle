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
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{V8InspectorChannel, V8InspectorChannelVtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::hash_table::{HashIteratorString_13, __hash_node};
use crate::lib::memory::{
    AllocationGuardAsyncHooksWrap, AllocationGuardDelayedTaskRunner, AllocationGuardModuleEmbedderData,
    AllocationGuardPAInSandboxAllocator, AllocationGuardWorker, AllocatorDestroyRangeReverseStringPairCounter,
    AllocatorModule, AllocatorStringHashValueTypeHashNodeF64, AllocatorWorker, SharedPtrEmplaceVtable,
    SharedPtrEmplaceVtable_2, UniquePtrAsyncContext, UniquePtrCachedData, UniquePtrCheckMessageFromWorkerTask,
    UniquePtrCleanUpWorkerTask, UniquePtrCompileSourceStream, UniquePtrD8WasmAsyncResolvePromiseTask,
    UniquePtrDelayedIdleTask, UniquePtrDelayedJob, UniquePtrDelayedTask, UniquePtrDelayedTasksPlatform,
    UniquePtrDummySourceStream, UniquePtrDynamicImportDataPtrHashNode, UniquePtrFileSourceStream,
    UniquePtrIsolatePtrValueTypeTreeNodeFunction, UniquePtrModuleGlobalHashValueTypeHashNode,
    UniquePtrOnMessageFromWorkerTask, UniquePtrPlatform, UniquePtrPredictablePlatform, UniquePtrRandomNumberGenerator,
    UniquePtrSerializationData, UniquePtrSetTimeoutTask, UniquePtrStringHashValueTypeHashNodeCounter,
    UniquePtrStringHashValueTypeHashNodeF64, UniquePtrStringPairValueTypeTreeNodeCachedData,
    UniquePtrStringPairValueTypeTreeNodeModule, UniquePtrStringPairValueTypeTreeNodeObject,
    UniquePtrStringValueTypeTreeNodeTimeTicks, UniquePtrTaskRunner, UniquePtrV8InspectorChannel,
    UniquePtrVoidPtrHashValueTypeHashNodeVoidPtr, UniquePtrWorkerSharedPtrHashNode, UniquePtrWorkerSharedPtrTreeNode,
    UniquePtrWorkerSharedPtrValueTypeTreeNode, __shared_weak_count, allocator, allocator_traits, construct_at,
    construct_at_hash_value_type___hash_node_hash_value_type___hash_node_allocator_ref_2, construct_at_pair,
    default_delete, shared_ptr, unique_ptr,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeNodeCachedData, TreeNodeFunction, __tree_node, __tree_node_destructor};
use crate::lib::tuple::{TupleMessage, tuple, tuple_5};
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use crate::lib::utility::{
    PairContextGlobalFunction, PairFunction, PairModuleGlobalConst, PairStringBasicStringConstCounterPtr,
    PairStringBasicStringConstF64, PairStringBasicStringScriptType, PairWorkerSharedPtrConst,
    __exception_guard_noexceptions, __make_exception_guard, pair, piecewise_construct_t,
};
use crate::opaque::{HashValueTypeF64, HashValueTypeStringModule, ValueTypeContext};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{
    CheckMessageFromWorkerTask, CheckMessageFromWorkerTaskVtable, CleanUpWorkerTask, CleanUpWorkerTaskVtable,
    CompileSourceStream, CompileSourceStreamVtable, Counter, D8WasmAsyncResolvePromiseTask,
    D8WasmAsyncResolvePromiseTaskVtable, DataDeleter, DummySourceStream, DummySourceStreamVtable, FileSourceStream,
    FileSourceStreamVtable, ModuleEmbedderData, OnMessageFromWorkerTask, OnMessageFromWorkerTaskVtable,
    PAInSandboxAllocator, SetTimeoutTask, SetTimeoutTaskVtable, Worker,
};
use crate::src::d8::d8_platforms::{
    DelayedIdleTask, DelayedIdleTaskVtable, DelayedJob, DelayedJobVtable, DelayedTask, DelayedTaskRunner,
    DelayedTaskVtable, DelayedTasksPlatform, DelayedTasksPlatformVtable, PredictablePlatform,
    PredictablePlatformVtable,
};
use crate::src::sandbox::sandbox::Sandbox;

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
impl rt::Destroy for AllocationGuardModuleEmbedderData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardModuleEmbedderData) { AllocationGuardModuleEmbedderData::destroy(this) }
}

impl rt::Destroy for AllocationGuardAsyncHooksWrap {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncHooksWrap) { AllocationGuardAsyncHooksWrap::destroy(this) }
}

impl rt::Destroy for AllocationGuardDelayedTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDelayedTaskRunner) { AllocationGuardDelayedTaskRunner::destroy(this) }
}

impl rt::Destroy for AllocationGuardPAInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardPAInSandboxAllocator) {
        AllocationGuardPAInSandboxAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWorker) { AllocationGuardWorker::destroy(this) }
}

impl allocator_traits<AllocatorStringHashValueTypeHashNodeF64> {
    #[inline]
    pub unsafe fn construct_string___hash_value_type___hash_node_allocator(
        p1: AllocatorStringHashValueTypeHashNodeF64,
        __p: *mut PairStringBasicStringConstF64,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        __construct_at_string_move_tuple(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorWorker> {
    #[inline]
    pub unsafe fn construct_context(
        p1: AllocatorWorker,
        __p: *mut PairWorkerSharedPtrConst,
        __args: shared_ptr<Worker>,
        __args_4: *mut PairContextGlobalFunction,
    ) {
        __construct_at_context(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_worker(p1: AllocatorWorker, __p: *mut PairWorkerSharedPtrConst) { __destroy_at_worker(__p); }
}

impl allocator_traits<allocator<TreeNodeFunction>> {
    #[inline]
    pub unsafe fn construct_isolate(
        p1: allocator<TreeNodeFunction>,
        __p: *mut pair<*mut Isolate, PairFunction>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const *mut Isolate>,
        __args_5: tuple_5,
    ) {
        __construct_at_isolate(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_isolate(p1: allocator<TreeNodeFunction>, __p: *mut pair<*mut Isolate, PairFunction>) {
        __destroy_at_isolate(__p);
    }
}

impl allocator_traits<allocator<PairStringBasicStringConstCounterPtr>> {
    #[inline]
    pub unsafe fn construct_string_pair_string_pair_ref(
        p1: allocator<PairStringBasicStringConstCounterPtr>,
        __p: *mut PairStringBasicStringConstCounterPtr,
        __args: *mut PairStringBasicStringConstCounterPtr,
    ) {
        __construct_at_string_pair_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<Worker>> {
    #[inline]
    pub unsafe fn construct_i8(p1: allocator<Worker>, __p: *mut Worker, __args: *mut Isolate, __args_4: *mut i8) {
        __construct_at_i8(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<TreeNodeCachedData>> {
    #[inline]
    pub unsafe fn destroy_string_pair_pair_string_pair___value_type___tree_node_allocator(
        p1: allocator<TreeNodeCachedData>,
        __p: *mut pair<PairStringBasicStringScriptType, UniquePtrCachedData>,
    ) {
        __destroy_at_string(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string___hash_value_type___hash_node(
    __location: *mut __hash_node<HashValueTypeF64, PairStringBasicStringConstF64>,
    __hash: usize,
    __na: AllocatorStringHashValueTypeHashNodeF64,
    __args: piecewise_construct_t,
    __args_2: tuple<*mut basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __hash_node<HashValueTypeF64, PairStringBasicStringConstF64> {
    __hash_node::<HashValueTypeF64, PairStringBasicStringConstF64>::construct_f64(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_worker_shared_ptr_pair(
    __location: *mut PairWorkerSharedPtrConst,
    __u1: shared_ptr<Worker>,
    __u2: *mut PairContextGlobalFunction,
) -> *mut PairWorkerSharedPtrConst {
    PairWorkerSharedPtrConst::construct_with_u1_context(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair(
    __location: *mut PairStringBasicStringConstF64,
    __pc: piecewise_construct_t,
    __first_args: tuple<*mut basic_string<i8>>,
    __second_args: tuple_5,
) -> *mut PairStringBasicStringConstF64 {
    PairStringBasicStringConstF64::construct_with_pc_f64(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_promise(
    __location: *mut TupleMessage,
    __u: *mut Global<Promise>,
    __u_2: *mut Global<Message>,
    __u_3: *mut Global<Value>,
) -> *mut TupleMessage {
    TupleMessage::construct_with_u::<*mut Global<Promise>, *mut Global<Message>>(__location, __u, __u_2, __u_3);
    __location
}

#[inline]
pub unsafe fn construct_at_context_scope(__location: *mut ContextScope, context: Local<Context>) -> *mut ContextScope {
    ContextScope::construct(__location, context);
    __location
}

#[inline]
pub unsafe fn construct_at_delayed_task_runner(
    __location: *mut DelayedTaskRunner,
    __args: shared_ptr<TaskRunner>,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTaskRunner {
    rt::new_at(__location, DelayedTaskRunner::new(<shared_ptr<TaskRunner>>::new_copy(__args), *__args_3))
}

#[inline]
pub unsafe fn construct_at_utf8_value(
    __location: *mut Utf8Value,
    isolate: *mut Isolate,
    obj: Local<Value>,
) -> *mut Utf8Value {
    Utf8Value::construct(__location, isolate, obj);
    __location
}

#[inline]
pub unsafe fn construct_at_worker(
    __location: *mut Worker,
    parent_isolate: *mut Isolate,
    script: *const i8,
) -> *mut Worker {
    Worker::construct(__location, parent_isolate, script);
    __location
}

#[inline]
pub unsafe fn __construct_at_string___hash_value_type___hash_node_allocator_ref(
    __location: *mut __hash_node<HashValueTypeF64, PairStringBasicStringConstF64>,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeF64,
    __args_4: piecewise_construct_t,
    __args_5: tuple<*mut basic_string<i8>>,
    __args_6: tuple_5,
) -> *mut __hash_node<HashValueTypeF64, PairStringBasicStringConstF64> {
    construct_at_string___hash_value_type___hash_node(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_module(
    __location: *mut __hash_node<HashValueTypeStringModule, PairModuleGlobalConst>,
    __args: usize,
    __args_3: AllocatorModule,
    __args_4: *mut PairModuleGlobalConst,
) -> *mut __hash_node<HashValueTypeStringModule, PairModuleGlobalConst> {
    construct_at_hash_value_type___hash_node_hash_value_type___hash_node_allocator_ref_2::<
        Global<Module>,
        basic_string<i8>,
        Global<Module>,
    >(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_context(
    __location: *mut PairWorkerSharedPtrConst,
    __args: shared_ptr<Worker>,
    __args_3: *mut PairContextGlobalFunction,
) -> *mut PairWorkerSharedPtrConst {
    construct_at_worker_shared_ptr_pair(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_move_tuple(
    __location: *mut PairStringBasicStringConstF64,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstF64 {
    construct_at_string_pair(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_pair_ptr(
    __location: *mut PairStringBasicStringConstCounterPtr,
    __args: *mut PairStringBasicStringConstCounterPtr,
) -> *mut PairStringBasicStringConstCounterPtr {
    construct_at_pair::<
        basic_string<i8>,
        *mut Counter,
        *const PairStringBasicStringConstCounterPtr,
        basic_string<i8>,
        *mut Counter,
    >(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_isolate(
    __location: *mut pair<*mut Isolate, PairFunction>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const *mut Isolate>,
    __args_4: tuple_5,
) -> *mut pair<*mut Isolate, PairFunction> {
    construct_at::<pair<*mut Isolate, PairFunction>>(
        __location,
        pair::<*mut Isolate, PairFunction>::with_pc_isolate(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_message(
    __location: *mut TupleMessage,
    __args: *mut Global<Promise>,
    __args_3: *mut Global<Message>,
    __args_4: *mut Global<Value>,
) -> *mut TupleMessage {
    construct_at_promise(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_context_scope(__location: *mut ContextScope, __args: Local<Context>) -> *mut ContextScope {
    construct_at_context_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut Utf8Value,
    __args: *mut Isolate,
    __args_3: Local<String>,
) -> *mut Utf8Value {
    construct_at_utf8_value(__location, __args, Local::<Value>::from_local(__args_3))
}

#[inline]
pub unsafe fn __construct_at_i8(__location: *mut Worker, __args: *mut Isolate, __args_3: *mut i8) -> *mut Worker {
    construct_at_worker(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_string(__loc: *mut pair<PairStringBasicStringScriptType, UniquePtrCachedData>) {
    pair::<PairStringBasicStringScriptType, UniquePtrCachedData>::destroy_cached_data(__loc);
}

#[inline]
pub unsafe fn __destroy_at_worker(__loc: *mut PairWorkerSharedPtrConst) {
    PairWorkerSharedPtrConst::destroy_context(__loc);
}

#[inline]
pub unsafe fn __destroy_at_isolate(__loc: *mut pair<*mut Isolate, PairFunction>) {
    pair::<*mut Isolate, PairFunction>::destroy_function(__loc);
}

impl SharedPtrEmplaceVtable<ModuleEmbedderData> {
    #[inline]
    pub unsafe fn construct_module_embedder_data(
        this: *mut Self,
        __a: allocator<ModuleEmbedderData>,
        __args: *mut Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ModuleEmbedderData>>::construct_allocator_ref_12::<Isolate>(
            allocator::<ModuleEmbedderData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<AsyncHooksWrap> {
    #[inline]
    pub unsafe fn construct_async_hooks_wrap(this: *mut Self, __a: allocator<AsyncHooksWrap>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncHooksWrap>>::construct_allocator_ref_6::<AsyncHooksWrap, *mut Isolate, false>(
            allocator::<AsyncHooksWrap> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<DelayedTaskRunner> {
    #[inline]
    pub unsafe fn construct_delayed_tasks_platform(
        this: *mut Self,
        __a: allocator<DelayedTaskRunner>,
        __args: shared_ptr<TaskRunner>,
        __args_3: *mut *mut DelayedTasksPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DelayedTaskRunner>>::construct_ptr_allocator_ref_2::<
            shared_ptr<TaskRunner>,
            *mut DelayedTasksPlatform,
            *mut shared_ptr<TaskRunner>,
            *mut DelayedTasksPlatform,
        >(
            allocator::<DelayedTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl SharedPtrEmplaceVtable<PAInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct_pa_in_sandbox_allocator(
        this: *mut Self,
        __a: allocator<PAInSandboxAllocator>,
        __args: *mut Sandbox,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<PAInSandboxAllocator>>::construct_sandbox(
            allocator::<PAInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<Worker> {
    #[inline]
    pub unsafe fn construct_i8(this: *mut Self, __a: allocator<Worker>, __args: *mut Isolate, __args_3: *mut i8) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_WORKER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Worker>>::construct_i8(
            allocator::<Worker> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<ModuleEmbedderData>,
) {
    SharedPtrEmplaceVtable::<ModuleEmbedderData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<ModuleEmbedderData>,
) {
    SharedPtrEmplaceVtable::<ModuleEmbedderData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<ModuleEmbedderData>,
) {
    SharedPtrEmplaceVtable::<ModuleEmbedderData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<ModuleEmbedderData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<ModuleEmbedderData>,
) {
    SharedPtrEmplaceVtable::<ModuleEmbedderData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<ModuleEmbedderData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<ModuleEmbedderData> {
        destroy: shared_ptr_emplace_module_embedder_data_vtable_destroy,
        delete: shared_ptr_emplace_module_embedder_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_module_embedder_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<AsyncHooksWrap>,
) {
    SharedPtrEmplaceVtable::<AsyncHooksWrap>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<AsyncHooksWrap>,
) {
    SharedPtrEmplaceVtable::<AsyncHooksWrap>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<AsyncHooksWrap>,
) {
    SharedPtrEmplaceVtable::<AsyncHooksWrap>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<AsyncHooksWrap>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<AsyncHooksWrap>,
) {
    SharedPtrEmplaceVtable::<AsyncHooksWrap>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<AsyncHooksWrap>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<AsyncHooksWrap> {
        destroy: shared_ptr_emplace_async_hooks_wrap_vtable_destroy,
        delete: shared_ptr_emplace_async_hooks_wrap_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_hooks_wrap_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DelayedTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DelayedTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<DelayedTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DelayedTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DelayedTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DelayedTaskRunner>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DelayedTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DelayedTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DelayedTaskRunner>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DelayedTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DelayedTaskRunner> {
        destroy: shared_ptr_emplace_delayed_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_delayed_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_delayed_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<PAInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<PAInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<PAInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<PAInSandboxAllocator>::destroy(p0);
    rt::operator_delete_aligned(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<PAInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<PAInSandboxAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<PAInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<PAInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<PAInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<PAInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<PAInSandboxAllocator> {
        destroy: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_worker_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<Worker>) {
    SharedPtrEmplaceVtable::<Worker>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable_delete(p0: *mut SharedPtrEmplaceVtable<Worker>) {
    SharedPtrEmplaceVtable::<Worker>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<Worker>) {
    SharedPtrEmplaceVtable::<Worker>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<Worker>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared_weak(p0: *mut SharedPtrEmplaceVtable<Worker>) {
    SharedPtrEmplaceVtable::<Worker>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WORKER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<Worker>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<Worker> {
            destroy: shared_ptr_emplace_worker_vtable_destroy,
            delete: shared_ptr_emplace_worker_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_worker_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_worker_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_worker_vtable___on_zero_shared_weak,
        },
    },));

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<Worker>,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> shared_ptr<Worker> {
    rt::object!(guard = AllocationGuardWorker::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<Worker>::construct_i8(AllocationGuardWorker::__get(guard), __alloc, __args, __args_3);
    let control_block = AllocationGuardWorker::__release_ptr(guard);
    <shared_ptr<Worker>>::__create_with_control_block_2(
        SharedPtrEmplaceVtable::<Worker>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared(__a: allocator<Worker>, __args: *mut Isolate, __args_3: *mut i8) -> shared_ptr<Worker> {
    __allocate_shared_impl(__a, __args, __args_3)
}

pub unsafe fn make_shared(__args: *mut Isolate, __args_2: *mut i8) -> shared_ptr<Worker> {
    allocate_shared(rt::zeroed!(allocator<Worker>), __args, __args_2)
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: *mut allocator<PairStringBasicStringConstCounterPtr>,
    mut __first1: __hash_map_iterator<HashIteratorString_13>,
    __last1: __hash_map_iterator<HashIteratorString_13>,
    mut __first2: *mut PairStringBasicStringConstCounterPtr,
) -> *mut PairStringBasicStringConstCounterPtr {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>,
        AllocatorDestroyRangeReverseStringPairCounter,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringPairCounter::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !eq::<basic_string<i8>, *mut Counter>(__first1, __last1) {
        allocator_traits::<allocator<PairStringBasicStringConstCounterPtr>>::construct_string_pair_string_pair_ref(
            *__alloc,
            __first2,
            __first1.deref(),
        );
        __hash_map_iterator::<HashIteratorString_13>::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringPairCounter>::__complete(&raw mut guard);
    __first2
}

impl default_delete<D8WasmAsyncResolvePromiseTask> {
    #[inline]
    pub unsafe fn call_d8_wasm_async_resolve_promise_task(self, __ptr: *mut D8WasmAsyncResolvePromiseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const D8WasmAsyncResolvePromiseTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CheckMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call_check_message_from_worker_task(self, __ptr: *mut CheckMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CheckMessageFromWorkerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CleanUpWorkerTask> {
    #[inline]
    pub unsafe fn call_clean_up_worker_task(self, __ptr: *mut CleanUpWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CleanUpWorkerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CompileSourceStream> {
    #[inline]
    pub unsafe fn call_compile_source_stream(self, __ptr: *mut CompileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompileSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DelayedIdleTask> {
    #[inline]
    pub unsafe fn call_delayed_idle_task(self, __ptr: *mut DelayedIdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedIdleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DelayedJob> {
    #[inline]
    pub unsafe fn call_delayed_job(self, __ptr: *mut DelayedJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DelayedTask> {
    #[inline]
    pub unsafe fn call_delayed_task(self, __ptr: *mut DelayedTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DelayedTasksPlatform> {
    #[inline]
    pub unsafe fn call_delayed_tasks_platform(self, __ptr: *mut DelayedTasksPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DummySourceStream> {
    #[inline]
    pub unsafe fn call_dummy_source_stream(self, __ptr: *mut DummySourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DummySourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FileSourceStream> {
    #[inline]
    pub unsafe fn call_file_source_stream(self, __ptr: *mut FileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FileSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OnMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call_on_message_from_worker_task(self, __ptr: *mut OnMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OnMessageFromWorkerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PredictablePlatform> {
    #[inline]
    pub unsafe fn call_predictable_platform(self, __ptr: *mut PredictablePlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PredictablePlatformVtable)).delete)(__ptr);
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

impl default_delete<V8InspectorChannel> {
    #[inline]
    pub unsafe fn call_v8_inspector_channel(self, __ptr: *mut V8InspectorChannel) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorChannelVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrStringPairValueTypeTreeNodeCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        Self::reset_string_pair___value_type___tree_node(this, std::ptr::null_mut::<TreeNodeCachedData>());
    }

    #[inline]
    pub unsafe fn reset_string_pair___value_type___tree_node(this: *mut Self, __p: *mut TreeNodeCachedData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeCachedData>>::call_string_pair___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrWorkerSharedPtrValueTypeTreeNode {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        Self::reset_worker(this, std::ptr::null_mut::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>());
    }

    #[inline]
    pub unsafe fn reset_worker(this: *mut Self, __p: *mut __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorWorker>::call_worker(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrIsolatePtrValueTypeTreeNodeFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) {
        Self::reset_isolate(this, std::ptr::null_mut::<TreeNodeFunction>());
    }

    #[inline]
    pub unsafe fn reset_isolate(this: *mut Self, __p: *mut TreeNodeFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeFunction>>::call_isolate(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr<u8, DataDeleter> {
    #[inline]
    pub unsafe fn reset_u8(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            DataDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl UniquePtrD8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn reset_d8_wasm_async_resolve_promise_task(this: *mut Self, __p: *mut D8WasmAsyncResolvePromiseTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<D8WasmAsyncResolvePromiseTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_d8_wasm_async_resolve_promise_task(tmp);
        }
    }
}

impl UniquePtrCheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn reset_check_message_from_worker_task(this: *mut Self, __p: *mut CheckMessageFromWorkerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CheckMessageFromWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_check_message_from_worker_task(tmp);
        }
    }
}

impl UniquePtrCleanUpWorkerTask {
    #[inline]
    pub unsafe fn reset_clean_up_worker_task(this: *mut Self, __p: *mut CleanUpWorkerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CleanUpWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_clean_up_worker_task(tmp);
        }
    }
}

impl UniquePtrCompileSourceStream {
    #[inline]
    pub unsafe fn reset_compile_source_stream(this: *mut Self, __p: *mut CompileSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CompileSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_compile_source_stream(tmp);
        }
    }
}

impl UniquePtrDelayedTasksPlatform {
    #[inline]
    pub unsafe fn reset_delayed_tasks_platform(this: *mut Self, __p: *mut DelayedTasksPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DelayedTasksPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_delayed_tasks_platform(tmp);
        }
    }
}

impl UniquePtrDelayedIdleTask {
    #[inline]
    pub unsafe fn reset_delayed_idle_task(this: *mut Self, __p: *mut DelayedIdleTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DelayedIdleTask> { _empty: 0, _of: std::marker::PhantomData }.call_delayed_idle_task(tmp);
        }
    }
}

impl UniquePtrDelayedJob {
    #[inline]
    pub unsafe fn reset_delayed_job(this: *mut Self, __p: *mut DelayedJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DelayedJob> { _empty: 0, _of: std::marker::PhantomData }.call_delayed_job(tmp);
        }
    }
}

impl UniquePtrDelayedTask {
    #[inline]
    pub unsafe fn reset_delayed_task(this: *mut Self, __p: *mut DelayedTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DelayedTask> { _empty: 0, _of: std::marker::PhantomData }.call_delayed_task(tmp);
        }
    }
}

impl UniquePtrDummySourceStream {
    #[inline]
    pub unsafe fn reset_dummy_source_stream(this: *mut Self, __p: *mut DummySourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DummySourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_dummy_source_stream(tmp);
        }
    }
}

impl UniquePtrFileSourceStream {
    #[inline]
    pub unsafe fn reset_file_source_stream(this: *mut Self, __p: *mut FileSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FileSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_file_source_stream(tmp);
        }
    }
}

impl UniquePtrOnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn reset_on_message_from_worker_task(this: *mut Self, __p: *mut OnMessageFromWorkerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OnMessageFromWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_on_message_from_worker_task(tmp);
        }
    }
}

impl UniquePtrPredictablePlatform {
    #[inline]
    pub unsafe fn reset_predictable_platform(this: *mut Self, __p: *mut PredictablePlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PredictablePlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_predictable_platform(tmp);
        }
    }
}

impl UniquePtrSetTimeoutTask {
    #[inline]
    pub unsafe fn reset_set_timeout_task(this: *mut Self, __p: *mut SetTimeoutTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SetTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }.call_set_timeout_task(tmp);
        }
    }
}

impl UniquePtrV8InspectorChannel {
    #[inline]
    pub unsafe fn reset_v8_inspector_channel(this: *mut Self, __p: *mut V8InspectorChannel) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorChannel> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_channel(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeF64) {
        UniquePtrStringHashValueTypeHashNodeF64::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeCounter) {
        UniquePtrStringHashValueTypeHashNodeCounter::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrModuleGlobalHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrModuleGlobalHashValueTypeHashNode) {
        UniquePtrModuleGlobalHashValueTypeHashNode::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskRunner) { UniquePtrTaskRunner::destroy_4(this) }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeVoidPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeVoidPtr) {
        UniquePtrVoidPtrHashValueTypeHashNodeVoidPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkerSharedPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerSharedPtrHashNode) { UniquePtrWorkerSharedPtrHashNode::destroy_4(this) }
}

impl rt::Destroy for UniquePtrDynamicImportDataPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDynamicImportDataPtrHashNode) {
        UniquePtrDynamicImportDataPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStringPairValueTypeTreeNodeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeTreeNodeModule) {
        UniquePtrStringPairValueTypeTreeNodeModule::destroy_21(this)
    }
}

impl rt::Destroy for UniquePtrStringPairValueTypeTreeNodeObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeTreeNodeObject) {
        UniquePtrStringPairValueTypeTreeNodeObject::destroy_21(this)
    }
}

impl rt::Destroy for UniquePtrStringPairValueTypeTreeNodeCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeTreeNodeCachedData) {
        UniquePtrStringPairValueTypeTreeNodeCachedData::destroy_cached_data(this)
    }
}

impl rt::Destroy for UniquePtrWorkerSharedPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerSharedPtrValueTypeTreeNode) {
        UniquePtrWorkerSharedPtrValueTypeTreeNode::destroy_context(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeTimeTicks {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeTimeTicks) {
        UniquePtrStringValueTypeTreeNodeTimeTicks::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrValueTypeTreeNodeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrValueTypeTreeNodeFunction) {
        UniquePtrIsolatePtrValueTypeTreeNodeFunction::destroy_function(this)
    }
}

impl rt::Destroy for UniquePtrWorkerSharedPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerSharedPtrTreeNode) {
        UniquePtrWorkerSharedPtrTreeNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrD8WasmAsyncResolvePromiseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrD8WasmAsyncResolvePromiseTask) {
        UniquePtrD8WasmAsyncResolvePromiseTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAsyncContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncContext) { UniquePtrAsyncContext::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCheckMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCheckMessageFromWorkerTask) {
        UniquePtrCheckMessageFromWorkerTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCleanUpWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCleanUpWorkerTask) { UniquePtrCleanUpWorkerTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCompileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompileSourceStream) {
        UniquePtrCompileSourceStream::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDelayedTasksPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedTasksPlatform) {
        UniquePtrDelayedTasksPlatform::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDelayedIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedIdleTask) { UniquePtrDelayedIdleTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDelayedJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedJob) { UniquePtrDelayedJob::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDelayedTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedTask) { UniquePtrDelayedTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDummySourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDummySourceStream) { UniquePtrDummySourceStream::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFileSourceStream) { UniquePtrFileSourceStream::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrOnMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOnMessageFromWorkerTask) {
        UniquePtrOnMessageFromWorkerTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPredictablePlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPredictablePlatform) {
        UniquePtrPredictablePlatform::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSerializationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSerializationData) { UniquePtrSerializationData::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrSetTimeoutTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSetTimeoutTask) { UniquePtrSetTimeoutTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRandomNumberGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRandomNumberGenerator) { UniquePtrRandomNumberGenerator::destroy_3(this) }
}

#[inline]
pub unsafe fn make_unique_with_args_delayed_tasks_platform(
    __args: *mut UniquePtrPlatform,
    __args_2: *mut isize,
) -> UniquePtrDelayedTasksPlatform {
    let p = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::construct_with_random_seed(p, UniquePtrPlatform::new_move(__args), *__args_2);
    UniquePtrDelayedTasksPlatform::with_p(p)
}

#[inline]
pub unsafe fn make_unique_dummy_source_stream(
    isolate: *mut Isolate,
    source: Local<String>,
) -> UniquePtrDummySourceStream {
    let p = rt::operator_new(size_of::<DummySourceStream>()) as *mut DummySourceStream;
    DummySourceStream::construct(p, isolate, source);
    UniquePtrDummySourceStream::with_p(p)
}

#[inline]
pub unsafe fn make_unique_file_source_stream(isolate: *mut Isolate, filename: *const i8) -> UniquePtrFileSourceStream {
    let p = rt::operator_new(size_of::<FileSourceStream>()) as *mut FileSourceStream;
    FileSourceStream::construct(p, isolate, filename);
    UniquePtrFileSourceStream::with_p(p)
}

#[inline]
pub unsafe fn make_unique_with_args_on_message_from_worker_task(
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<Function>,
    __args_4: *mut UniquePtrSerializationData,
) -> UniquePtrOnMessageFromWorkerTask {
    UniquePtrOnMessageFromWorkerTask::with_p(rt::new_at(
        rt::operator_new(size_of::<OnMessageFromWorkerTask>()) as *mut OnMessageFromWorkerTask,
        OnMessageFromWorkerTask::new(
            __args,
            __args_2,
            Local::<Value>::from_local_function(__args_3),
            UniquePtrSerializationData::new_move(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_random_number_generator(seed: isize) -> UniquePtrRandomNumberGenerator {
    let p = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::construct_with_seed(p, seed);
    UniquePtrRandomNumberGenerator::with_p(p)
}
