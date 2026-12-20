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
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Platform, TaskRunner};
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::hash_table::{
    HashNodeCounter, HashNodeDelayedTaskRunner, HashNodeF64, HashNodeStringBasicStringModule, HashNodeVoidVoid,
    __hash_iterator, __hash_node_destructor,
};
use crate::lib::memory::{
    AllocationGuardAsyncHooksWrap, AllocationGuardDelayedTaskRunner, AllocationGuardModuleEmbedderData,
    AllocationGuardPAInSandboxAllocator, AllocationGuardWorker, AllocatorDestroyRangeReverse,
    AllocatorDestroyRangeReverseStringGlobal, AllocatorDestroyRangeReverseStringPairCounter, AllocatorStringGlobal,
    SharedPtrEmplaceVtable, UniquePtrAsyncContext, UniquePtrDynamicImportData, UniquePtrIsolateValueType,
    UniquePtrStringPairValueTypeCachedData, UniquePtrStringPairValueTypeModule, UniquePtrStringPairValueTypeObject,
    UniquePtrWorkerHashNode, UniquePtrWorkerTreeNode, UniquePtrWorkerValueType, __allocator_destroy_pair,
    __allocator_destroy_tuple, __shared_ptr_emplace, __shared_weak_count, allocator, allocator_traits, construct_at,
    default_delete, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeTimeTicks, TreeNodeU32U32, __tree_node, __tree_node_destructor};
use crate::lib::tuple::{TuplePromise, tuple_0, tuple_1, tuple_1_2};
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairWorkerConst, __exception_guard_noexceptions,
    __make_exception_guard, pair, piecewise_construct_t,
};
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{
    CheckMessageFromWorkerTask, CleanUpWorkerTask, CompileSourceStream, Counter, D8WasmAsyncResolvePromiseTask,
    DataDeleter, DummySourceStream, FileSourceStream, ModuleEmbedderData, OnMessageFromWorkerTask,
    PAInSandboxAllocator, SerializationData, SetTimeoutTask, Worker,
};
use crate::src::d8::d8_platforms::{
    DelayedIdleTask, DelayedJob, DelayedTask, DelayedTaskRunner, DelayedTasksPlatform, PredictablePlatform,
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

impl allocator_traits<allocator<HashNodeF64>> {
    #[inline]
    pub unsafe fn construct_string_allocator_hash_value_type(
        p1: allocator<HashNodeF64>,
        __p: *mut pair<string, f64>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut string>,
        __args_3: tuple_0,
    ) {
        __construct_at_piecewise_construct_t_string(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>> {
    #[inline]
    pub unsafe fn construct_isolate(
        p1: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
        __p: *mut PairIsolateConstFunction,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Isolate>,
        __args_3: tuple_0,
    ) {
        __construct_at_piecewise_construct_t_isolate(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn destroy_isolate(
        p1: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
        __p: *mut PairIsolateConstFunction,
    ) {
        __destroy_at_isolate(__p);
    }
}

impl allocator_traits<allocator<pair<string, *mut Counter>>> {
    #[inline]
    pub unsafe fn construct_string_basic_string(
        p1: allocator<pair<string, *mut Counter>>,
        __p: *mut pair<string, *mut Counter>,
        __args: *mut pair<string, *mut Counter>,
    ) {
        __construct_at_string_2(__p, __args);
    }
}

impl allocator_traits<AllocatorStringGlobal> {
    #[inline]
    pub unsafe fn construct_string(
        p1: AllocatorStringGlobal,
        __p: *mut pair<Global<String>, Global<Module>>,
        __args: *mut pair<Global<String>, Global<Module>>,
    ) {
        __construct_at_string_pair(__p, __args);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>> {
    #[inline]
    pub unsafe fn destroy_string_pair_value_type(
        p1: allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
        __p: *mut PairStringPairConstCachedData,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>> {
    #[inline]
    pub unsafe fn destroy_worker(
        p1: allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
        __p: *mut PairWorkerConst,
    ) {
        __destroy_at_worker(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut HashNodeF64,
    __hash: usize,
    __na: allocator<HashNodeF64>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut string>,
    __args_3: tuple_0,
) -> *mut HashNodeF64 {
    HashNodeF64::construct_f64(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_module(
    __location: *mut HashNodeStringBasicStringModule,
    __hash: usize,
    __na: allocator<HashNodeStringBasicStringModule>,
    __args: *mut pair<Global<Module>, string>,
) -> *mut HashNodeStringBasicStringModule {
    HashNodeStringBasicStringModule::construct_i8(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_u32(
    __location: *mut TreeNodeU32U32,
    __na: allocator<TreeNodeU32U32>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut u32>,
    __args_3: tuple_0,
) -> *mut TreeNodeU32U32 {
    TreeNodeU32U32::construct_u32_move(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_isolate(
    __location: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
    __na: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *mut Isolate>,
    __args_3: tuple_0,
) -> *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction> {
    __tree_node::<ValueTypeFunction, PairIsolateConstFunction>::construct_isolate(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_worker_shared_ptr(
    __location: *mut PairWorkerConst,
    __u1: shared_ptr<Worker>,
    __u2: *mut pair<Global<Context>, Global<Function>>,
) -> *mut PairWorkerConst {
    PairWorkerConst::construct_with_u1_worker(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_string_move(
    __location: *mut pair<Global<String>, Global<Module>>,
    __u1: *mut Global<String>,
    __u2: *mut Global<Module>,
) -> *mut pair<Global<String>, Global<Module>> {
    pair::<Global<String>, Global<Module>>::construct_with_u1_global(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair(
    __location: *mut pair<Global<String>, Global<Module>>,
    p1: *mut pair<Global<String>, Global<Module>>,
) -> *mut pair<Global<String>, Global<Module>> {
    pair::<Global<String>, Global<Module>>::construct_move_global_pair_move(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_promise(
    __location: *mut TuplePromise,
    __u: *mut Global<Promise>,
    __u_2: *mut Global<Message>,
    __u_3: *mut Global<Value>,
) -> *mut TuplePromise {
    TuplePromise::construct_with_3_u_promise(__location, __u, __u_2, __u_3);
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
    __args_2: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTaskRunner {
    rt::new_at(__location, DelayedTaskRunner::new(<shared_ptr<TaskRunner>>::new_copy(__args), *__args_2))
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
pub unsafe fn __construct_at_i32(
    __location: *mut HashNodeStringBasicStringModule,
    __args: i32,
    __args_2: allocator<HashNodeStringBasicStringModule>,
    __args_3: *mut pair<Global<Module>, string>,
) -> *mut HashNodeStringBasicStringModule {
    construct_at_module(__location, __args as usize, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: *mut HashNodeStringBasicStringModule,
    __args: usize,
    __args_2: allocator<HashNodeStringBasicStringModule>,
    __args_3: *mut pair<Global<Module>, string>,
) -> *mut HashNodeStringBasicStringModule {
    construct_at_module(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_u32(
    __location: *mut TreeNodeU32U32,
    __args: allocator<TreeNodeU32U32>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1_2<*mut u32>,
    __args_4: tuple_0,
) -> *mut TreeNodeU32U32 {
    construct_at_u32(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_isolate_value_type(
    __location: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
    __args: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const *mut Isolate>,
    __args_4: tuple_0,
) -> *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction> {
    construct_at_isolate(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_worker(
    __location: *mut PairWorkerConst,
    __args: shared_ptr<Worker>,
    __args_2: *mut pair<Global<Context>, Global<Function>>,
) -> *mut PairWorkerConst {
    construct_at_worker_shared_ptr(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_string(
    __location: *mut pair<string, f64>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut string>,
    __args_3: tuple_0,
) -> *mut pair<string, f64> {
    construct_at::<pair<string, f64>>(__location, pair::<string, f64>::with_pc_f64(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_string_2(
    __location: *mut pair<string, *mut Counter>,
    __args: *mut pair<string, *mut Counter>,
) -> *mut pair<string, *mut Counter> {
    construct_at::<pair<string, *mut Counter>>(__location, pair::<string, *mut Counter>::from_pair_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: *mut pair<Global<String>, Global<Module>>,
    __args: *mut pair<Global<String>, Global<Module>>,
) -> *mut pair<Global<String>, Global<Module>> {
    construct_at_string_pair(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut pair<Global<String>, Global<Module>>,
    __args: *mut Global<String>,
    __args_2: *mut Global<Module>,
) -> *mut pair<Global<String>, Global<Module>> {
    construct_at_string_move(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_isolate(
    __location: *mut PairIsolateConstFunction,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *mut Isolate>,
    __args_3: tuple_0,
) -> *mut PairIsolateConstFunction {
    construct_at::<PairIsolateConstFunction>(
        __location,
        PairIsolateConstFunction::with_pc_function(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_promise(
    __location: *mut TuplePromise,
    __args: *mut Global<Promise>,
    __args_2: *mut Global<Message>,
    __args_3: *mut Global<Value>,
) -> *mut TuplePromise {
    construct_at_promise(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_context(__location: *mut ContextScope, __args: Local<Context>) -> *mut ContextScope {
    construct_at_context_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_isolate_ref_utf8_value(
    __location: *mut Utf8Value,
    __args: *mut Isolate,
    __args_2: Local<String>,
) -> *mut Utf8Value {
    construct_at_utf8_value(__location, __args, Local::<Value>::from_local(__args_2))
}

#[inline]
pub unsafe fn __construct_at_isolate_ref_worker(
    __location: *mut Worker,
    __args: *mut Isolate,
    __args_2: *mut i8,
) -> *mut Worker {
    construct_at_worker(__location, __args, __args_2)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_string(__loc: *mut PairStringPairConstCachedData) {
    PairStringPairConstCachedData::destroy_cached_data(__loc);
}

#[inline]
pub unsafe fn __destroy_at_worker(__loc: *mut PairWorkerConst) { PairWorkerConst::destroy_context(__loc); }

#[inline]
pub unsafe fn __destroy_at_isolate(__loc: *mut PairIsolateConstFunction) {
    PairIsolateConstFunction::destroy_function(__loc);
}

impl __shared_ptr_emplace<ModuleEmbedderData> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<ModuleEmbedderData>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE);
        allocator_traits::<allocator<ModuleEmbedderData>>::construct_allocator_15::<Isolate>(
            allocator::<ModuleEmbedderData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<AsyncHooksWrap> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<AsyncHooksWrap>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE);
        allocator_traits::<allocator<AsyncHooksWrap>>::construct::<
            AsyncHooksWrap,
            *mut Isolate,
            (),
            false,
            (),
            (),
            false,
        >(
            allocator::<AsyncHooksWrap> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args
        );
    }
}

impl __shared_ptr_emplace<DelayedTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<DelayedTaskRunner>,
        __args: shared_ptr<TaskRunner>,
        __args_2: *mut *mut DelayedTasksPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE);
        allocator_traits::<allocator<DelayedTaskRunner>>::construct_ptr_allocator::<
            shared_ptr<TaskRunner>,
            *mut DelayedTasksPlatform,
            *mut shared_ptr<TaskRunner>,
            *mut DelayedTasksPlatform,
        >(
            allocator::<DelayedTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<PAInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<PAInSandboxAllocator>, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE);
        allocator_traits::<allocator<PAInSandboxAllocator>>::construct_sandbox(
            allocator::<PAInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<Worker> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<Worker>, __args: *mut Isolate, __args_2: *mut i8) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_WORKER_VTABLE);
        allocator_traits::<allocator<Worker>>::construct_ptr_ref::<
            allocator<Worker>,
            Worker,
            *mut Isolate,
            *mut i8,
            *mut *mut Isolate,
            *mut i8,
        >(
            allocator::<Worker> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args, __args_2
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_destroy(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    __shared_ptr_emplace::<ModuleEmbedderData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    __shared_ptr_emplace::<ModuleEmbedderData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    __shared_ptr_emplace::<ModuleEmbedderData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<ModuleEmbedderData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    __shared_ptr_emplace::<ModuleEmbedderData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<ModuleEmbedderData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<ModuleEmbedderData> {
        destroy: shared_ptr_emplace_module_embedder_data_vtable_destroy,
        delete: shared_ptr_emplace_module_embedder_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_module_embedder_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_destroy(p0: *mut __shared_ptr_emplace<AsyncHooksWrap>) {
    __shared_ptr_emplace::<AsyncHooksWrap>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_delete(p0: *mut __shared_ptr_emplace<AsyncHooksWrap>) {
    __shared_ptr_emplace::<AsyncHooksWrap>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<AsyncHooksWrap>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE: rt::Const<
    (rt::VTable<SharedPtrEmplaceVtable<AsyncHooksWrap>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<AsyncHooksWrap> {
        destroy: shared_ptr_emplace_async_hooks_wrap_vtable_destroy,
        delete: shared_ptr_emplace_async_hooks_wrap_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_hooks_wrap_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable_destroy(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    __shared_ptr_emplace::<DelayedTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    __shared_ptr_emplace::<DelayedTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    __shared_ptr_emplace::<DelayedTaskRunner>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DelayedTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    __shared_ptr_emplace::<DelayedTaskRunner>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DelayedTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<DelayedTaskRunner> {
        destroy: shared_ptr_emplace_delayed_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_delayed_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_delayed_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable_destroy(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    __shared_ptr_emplace::<PAInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    __shared_ptr_emplace::<PAInSandboxAllocator>::destroy(p0);
    rt::operator_delete_aligned(p0 as *mut rt::c_void, 64usize);
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    __shared_ptr_emplace::<PAInSandboxAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<PAInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    __shared_ptr_emplace::<PAInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<PAInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<PAInSandboxAllocator> {
        destroy: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_worker_vtable_destroy(p0: *mut __shared_ptr_emplace<Worker>) {
    __shared_ptr_emplace::<Worker>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable_delete(p0: *mut __shared_ptr_emplace<Worker>) {
    __shared_ptr_emplace::<Worker>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Worker>) {
    __shared_ptr_emplace::<Worker>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Worker>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Worker>) {
    __shared_ptr_emplace::<Worker>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WORKER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Worker>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<Worker> {
            destroy: shared_ptr_emplace_worker_vtable_destroy,
            delete: shared_ptr_emplace_worker_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_worker_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_worker_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_worker_vtable___on_zero_shared_weak,
        },
    },));

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<Worker>,
    __args: *mut Isolate,
    __args_2: *mut i8,
) -> shared_ptr<Worker> {
    rt::object!(guard = AllocationGuardWorker::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<Worker>::construct(AllocationGuardWorker::__get(guard), __alloc, __args, __args_2);
    let control_block = AllocationGuardWorker::__release_ptr(guard);
    <shared_ptr<Worker>>::__create_with_control_block_2(
        __shared_ptr_emplace::<Worker>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared(__a: allocator<Worker>, __args: *mut Isolate, __args_2: *mut i8) -> shared_ptr<Worker> {
    __allocate_shared_impl(__a, __args, __args_2)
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
    __alloc: *mut allocator<pair<string, *mut Counter>>,
    mut __first1: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    __last1: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    mut __first2: *mut pair<string, *mut Counter>,
) -> *mut pair<string, *mut Counter> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>,
        AllocatorDestroyRangeReverseStringPairCounter,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringPairCounter::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !eq::<string, *mut Counter>(__first1, __last1) {
        allocator_traits::<allocator<pair<string, *mut Counter>>>::construct_string_basic_string(
            *__alloc,
            __first2,
            __first1.deref(),
        );
        __hash_map_iterator::<__hash_iterator<*mut HashNodeCounter>>::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringPairCounter>::__complete(&raw mut guard);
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
pub unsafe fn __uninitialized_allocator_relocate_string(
    __alloc: *mut AllocatorStringGlobal,
    __first: *mut pair<Global<String>, Global<Module>>,
    __last: *mut pair<Global<String>, Global<Module>>,
    mut __result: *mut pair<Global<String>, Global<Module>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringGlobal>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringGlobal>,
            AllocatorDestroyRangeReverseStringGlobal,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseStringGlobal::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<AllocatorStringGlobal>::construct_string(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringGlobal>::__complete(&raw mut guard);
        __allocator_destroy_pair::<Global<String>, Global<Module>>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_promise(
    __alloc: *mut allocator<TuplePromise>,
    __first: *mut TuplePromise,
    __last: *mut TuplePromise,
    mut __result: *mut TuplePromise,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<TuplePromise>, *mut TuplePromise>>
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<TuplePromise>, *mut TuplePromise>>,
            AllocatorDestroyRangeReverse<allocator<TuplePromise>, *mut TuplePromise>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<TuplePromise>, *mut TuplePromise>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TuplePromise>>::construct_ref_5::<
                allocator<TuplePromise>,
                TuplePromise,
                *mut TuplePromise,
                0,
            >(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<TuplePromise>, *mut TuplePromise>>::__complete(&raw mut guard);
        __allocator_destroy_tuple::<Global<Promise>, Global<Message>, Global<Value>>(__alloc, __first, __last);
    }
}

impl UniquePtrStringPairValueTypeCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        Self::reset_string_value_type_pair(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_pair(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::call(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrWorkerValueType {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        Self::reset_worker(this, std::ptr::null_mut::<__tree_node<ValueTypeContext, PairWorkerConst>>());
    }

    #[inline]
    pub unsafe fn reset_worker(this: *mut Self, __p: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::call(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrIsolateValueType {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) {
        Self::reset_isolate(this, std::ptr::null_mut::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>());
    }

    #[inline]
    pub unsafe fn reset_isolate(this: *mut Self, __p: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::call(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl unique_ptr<u8, DataDeleter> {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            DataDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>>) {
        <unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>>>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>>) {
        <unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>>>::destroy_7(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        HashNodeStringBasicStringModule,
        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::destroy_6(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeDelayedTaskRunner, __hash_node_destructor<allocator<HashNodeDelayedTaskRunner>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeDelayedTaskRunner,
            __hash_node_destructor<allocator<HashNodeDelayedTaskRunner>>,
        >,
    ) {
        <unique_ptr_2<HashNodeDelayedTaskRunner, __hash_node_destructor<allocator<HashNodeDelayedTaskRunner>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>>) {
        <unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWorkerHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerHashNode) { UniquePtrWorkerHashNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrDynamicImportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDynamicImportData) { UniquePtrDynamicImportData::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStringPairValueTypeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeModule) {
        UniquePtrStringPairValueTypeModule::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrStringPairValueTypeObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeObject) {
        UniquePtrStringPairValueTypeObject::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrStringPairValueTypeCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeCachedData) {
        UniquePtrStringPairValueTypeCachedData::destroy_cached_data(this)
    }
}

impl rt::Destroy for UniquePtrWorkerValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerValueType) { UniquePtrWorkerValueType::destroy_context(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>,
    ) {
        <unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>>::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrIsolateValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateValueType) { UniquePtrIsolateValueType::destroy_function(this) }
}

impl rt::Destroy for UniquePtrWorkerTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerTreeNode) { UniquePtrWorkerTreeNode::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>>,
    ) {
        unique_ptr::<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrAsyncContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncContext) { UniquePtrAsyncContext::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>>) {
        unique_ptr::<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>>) {
        unique_ptr::<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CompileSourceStream, default_delete<CompileSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompileSourceStream, default_delete<CompileSourceStream>>) {
        unique_ptr::<CompileSourceStream, default_delete<CompileSourceStream>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>) {
        unique_ptr::<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DelayedIdleTask, default_delete<DelayedIdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedIdleTask, default_delete<DelayedIdleTask>>) {
        unique_ptr::<DelayedIdleTask, default_delete<DelayedIdleTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DelayedJob, default_delete<DelayedJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedJob, default_delete<DelayedJob>>) {
        unique_ptr::<DelayedJob, default_delete<DelayedJob>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DelayedTask, default_delete<DelayedTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedTask, default_delete<DelayedTask>>) {
        unique_ptr::<DelayedTask, default_delete<DelayedTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DummySourceStream, default_delete<DummySourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DummySourceStream, default_delete<DummySourceStream>>) {
        unique_ptr::<DummySourceStream, default_delete<DummySourceStream>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FileSourceStream, default_delete<FileSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FileSourceStream, default_delete<FileSourceStream>>) {
        unique_ptr::<FileSourceStream, default_delete<FileSourceStream>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>>) {
        unique_ptr::<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PredictablePlatform, default_delete<PredictablePlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PredictablePlatform, default_delete<PredictablePlatform>>) {
        unique_ptr::<PredictablePlatform, default_delete<PredictablePlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SerializationData, default_delete<SerializationData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SerializationData, default_delete<SerializationData>>) {
        unique_ptr::<SerializationData, default_delete<SerializationData>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>) {
        unique_ptr::<SetTimeoutTask, default_delete<SetTimeoutTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>>) {
        unique_ptr::<RandomNumberGenerator, default_delete<RandomNumberGenerator>>::destroy_3(this)
    }
}

#[inline]
pub unsafe fn make_unique_args_delayed_tasks_platform(
    __args: *mut unique_ptr<Platform, default_delete<Platform>>,
    __args_2: *mut isize,
) -> unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>> {
    let p = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::construct_with_random_seed(
        p,
        unique_ptr::<Platform, default_delete<Platform>>::new_move(__args),
        *__args_2,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_args_on_message_from_worker_task(
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<Function>,
    __args_4: *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
) -> unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>> {
    unique_ptr::<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>>::with_p(rt::new_at(
        rt::operator_new(size_of::<OnMessageFromWorkerTask>()) as *mut OnMessageFromWorkerTask,
        OnMessageFromWorkerTask::new(
            __args,
            __args_2,
            Local::<Value>::from_local_function(__args_3),
            unique_ptr::<SerializationData, default_delete<SerializationData>>::new_move(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique(seed: isize) -> unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>> {
    let p = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::construct_with_seed(p, seed);
    unique_ptr::with_p(p)
}
