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
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_function::Function;
use crate::include::v8_inspector::V8InspectorChannel;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Platform, TaskRunner};
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_promise::Promise;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::hash_table::{
    HashNodeCounter, HashNodeDelayedTaskRunner, HashNodeF64, HashNodeStringBasicStringModule,
    HashNodeStringBasicStringString, HashNodeVoidVoid, __hash_iterator, __hash_node, __hash_node_destructor,
};
use crate::lib::memory::{
    AllocationGuardAsyncHooksWrap, AllocationGuardDelayedTaskRunner, AllocationGuardModuleEmbedderData,
    AllocationGuardPAInSandboxAllocator, AllocationGuardWorker, AllocatorDestroyRangeReverseStringPairCounter,
    SharedPtrEmplaceVtable, UniquePtrAsyncContext, UniquePtrDynamicImportData, UniquePtrIsolateValueType,
    UniquePtrStringPairValueTypeCachedData, UniquePtrStringPairValueTypeModule, UniquePtrStringPairValueTypeObject,
    UniquePtrWorkerHashNode, UniquePtrWorkerTreeNode, UniquePtrWorkerValueType, __shared_ptr_emplace,
    __shared_weak_count, allocator, allocator_traits, construct_at_with_value, default_delete, shared_ptr, unique_ptr,
    unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeTimeTicks, __tree_node, __tree_node_destructor};
use crate::lib::tuple::TuplePromise;
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule, PairStringPairConstObject,
    PairWorkerConst, __exception_guard_noexceptions, __make_exception_guard, pair,
};
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{
    BundlePart, CheckMessageFromWorkerTask, CleanUpWorkerTask, CompileSourceStream, Counter,
    D8WasmAsyncResolvePromiseTask, DataDeleter, DummySourceStream, DynamicImportData, ExecutionItem, FileSourceStream,
    ModuleEmbedderData, OnMessageFromWorkerTask, PAInSandboxAllocator, Realm, SerializationData, SetTimeoutTask,
    Worker,
};
use crate::src::d8::d8_platforms::{
    DelayedIdleTask, DelayedJob, DelayedTask, DelayedTaskRunner, DelayedTasksPlatform, PredictablePlatform,
};
use crate::src::sandbox::sandbox::Sandbox;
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
impl rt::Destroy for AllocationGuardModuleEmbedderData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardModuleEmbedderData) {
        AllocationGuardModuleEmbedderData::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardAsyncHooksWrap {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncHooksWrap) { AllocationGuardAsyncHooksWrap::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardDelayedTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDelayedTaskRunner) { AllocationGuardDelayedTaskRunner::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardPAInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardPAInSandboxAllocator) {
        AllocationGuardPAInSandboxAllocator::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWorker) { AllocationGuardWorker::destroy(&*this) }
}

impl allocator_traits<allocator<pair<string, Ptr<Counter>>>> {
    #[inline]
    pub unsafe fn construct_string_basic_string(
        p1: allocator<pair<string, Ptr<Counter>>>,
        __p: Ptr<pair<string, Ptr<Counter>>>,
        __args: Ptr<pair<string, Ptr<Counter>>>,
    ) {
        __construct_at_string(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: Ptr<HashNodeStringBasicStringString>,
    __hash: usize,
    __na: allocator<HashNodeStringBasicStringString>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<HashNodeStringBasicStringString> {
    __location.construct_string(__hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_promise(
    __location: Ptr<TuplePromise>,
    __u: Ptr<Global<Promise>>,
    __u_2: Ptr<Global<Message>>,
    __u_3: Ptr<Global<Value>>,
) -> Ptr<TuplePromise> {
    __location.construct_with_3_values::<Global<Promise>, _, _>(__u, __u_2, __u_3);
    __location
}

#[inline]
pub unsafe fn construct_at_module_embedder_data(
    __location: Ptr<ModuleEmbedderData>,
    isolate: Ptr<Isolate>,
) -> Ptr<ModuleEmbedderData> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_context_scope(__location: Ptr<ContextScope>, context: Local<Context>) -> Ptr<ContextScope> {
    __location.construct(context);
    __location
}

#[inline]
pub unsafe fn construct_at_delayed_task_runner(
    __location: Ptr<DelayedTaskRunner>,
    __args: shared_ptr<TaskRunner>,
    __args_2: Ptr<Ptr<DelayedTasksPlatform>>,
) -> Ptr<DelayedTaskRunner> {
    rt::new_at(__location, DelayedTaskRunner::new(shared_ptr::new_copy(__args), *__args_2))
}

#[inline]
pub unsafe fn construct_at_pa_in_sandbox_allocator(
    __location: Ptr<PAInSandboxAllocator>,
    sandbox: Ptr<Sandbox>,
) -> Ptr<PAInSandboxAllocator> {
    __location.construct(sandbox);
    __location
}

#[inline]
pub unsafe fn construct_at_realm(__location: Ptr<Realm>, p1: Ptr<Realm>) -> Ptr<Realm> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_shared_value_conveyor(
    __location: Ptr<SharedValueConveyor>,
    p1: Ptr<SharedValueConveyor>,
) -> Ptr<SharedValueConveyor> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_utf8_value(
    __location: Ptr<Utf8Value>,
    isolate: Ptr<Isolate>,
    obj: Local<Value>,
) -> Ptr<Utf8Value> {
    __location.construct(isolate, obj);
    __location
}

#[inline]
pub unsafe fn construct_at_worker(
    __location: Ptr<Worker>,
    parent_isolate: Ptr<Isolate>,
    script: Ptr<i8>,
) -> Ptr<Worker> {
    __location.construct(parent_isolate, script);
    __location
}

#[inline]
pub unsafe fn __construct_at_i32(
    __location: Ptr<HashNodeStringBasicStringString>,
    __args: i32,
    __args_2: allocator<HashNodeStringBasicStringString>,
    __args_3: Ptr<string>,
    __args_4: Ptr<string>,
) -> Ptr<HashNodeStringBasicStringString> {
    construct_at_string(__location, __args as usize, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: Ptr<HashNodeStringBasicStringString>,
    __args: usize,
    __args_2: allocator<HashNodeStringBasicStringString>,
    __args_3: Ptr<string>,
    __args_4: Ptr<string>,
) -> Ptr<HashNodeStringBasicStringString> {
    construct_at_string(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: Ptr<pair<string, Ptr<Counter>>>,
    __args: Ptr<pair<string, Ptr<Counter>>>,
) -> Ptr<pair<string, Ptr<Counter>>> {
    construct_at_with_value(__location, pair::<string, Ptr<Counter>>::from_pair_copy(__args))
}

#[inline]
pub unsafe fn __construct_at_isolate(
    __location: Ptr<ModuleEmbedderData>,
    __args: Ptr<Isolate>,
) -> Ptr<ModuleEmbedderData> {
    construct_at_module_embedder_data(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_context(__location: Ptr<ContextScope>, __args: Local<Context>) -> Ptr<ContextScope> {
    construct_at_context_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_sandbox(
    __location: Ptr<PAInSandboxAllocator>,
    __args: Ptr<Sandbox>,
) -> Ptr<PAInSandboxAllocator> {
    construct_at_pa_in_sandbox_allocator(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_realm(__location: Ptr<Realm>, __args: Ptr<Realm>) -> Ptr<Realm> {
    construct_at_realm(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_shared_value_conveyor(
    __location: Ptr<SharedValueConveyor>,
    __args: Ptr<SharedValueConveyor>,
) -> Ptr<SharedValueConveyor> {
    construct_at_shared_value_conveyor(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_isolate_ref(
    __location: Ptr<Utf8Value>,
    __args: Ptr<Isolate>,
    __args_2: Local<String>,
) -> Ptr<Utf8Value> {
    construct_at_utf8_value(__location, __args, Local::from_local(__args_2))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_execution_item(__loc: Ptr<ExecutionItem>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_module_embedder_data(__loc: Ptr<ModuleEmbedderData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_async_hooks_wrap(__loc: Ptr<AsyncHooksWrap>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_bundle_part(__loc: Ptr<BundlePart>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_delayed_task_runner(__loc: Ptr<DelayedTaskRunner>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_pa_in_sandbox_allocator(__loc: Ptr<PAInSandboxAllocator>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_realm(__loc: Ptr<Realm>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_worker(__loc: Ptr<Worker>) { __loc.destroy(); }

impl __shared_ptr_emplace<ModuleEmbedderData> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<ModuleEmbedderData>, __args: Ptr<Isolate>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE));
        allocator_traits::<allocator<ModuleEmbedderData>>::construct_with_arg::<_, Ptr<Isolate>, _, _, 0, 0, false>(
            allocator::<ModuleEmbedderData> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<AsyncHooksWrap> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<AsyncHooksWrap>, __args: Ptr<Isolate>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE));
        allocator_traits::<allocator<AsyncHooksWrap>>::construct_with_arg::<_, Ptr<Ptr<Isolate>>, _, _, 0, 0, false>(
            allocator::<AsyncHooksWrap> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DelayedTaskRunner> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<DelayedTaskRunner>,
        __args: shared_ptr<TaskRunner>,
        __args_2: Ptr<Ptr<DelayedTasksPlatform>>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE));
        allocator_traits::construct_with_2_args_allocator::<
            _,
            Ptr<shared_ptr<TaskRunner>>,
            Ptr<DelayedTasksPlatform>,
            _,
            _,
        >(allocator::<DelayedTaskRunner> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args, __args_2);
    }
}

impl __shared_ptr_emplace<PAInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<PAInSandboxAllocator>, __args: Ptr<Sandbox>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE));
        allocator_traits::<allocator<PAInSandboxAllocator>>::construct_with_arg::<_, Ptr<Sandbox>, _, _, 0, 0, false>(
            allocator::<PAInSandboxAllocator> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<Worker> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<Worker>, __args: Ptr<Isolate>, __args_2: Ptr<i8>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_WORKER_VTABLE));
        allocator_traits::<allocator<Worker>>::construct_with_2_args_ref_2(
            allocator::<Worker> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_destroy(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable_delete(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<ModuleEmbedderData>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_MODULE_EMBEDDER_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<ModuleEmbedderData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<ModuleEmbedderData> {
        destroy: shared_ptr_emplace_module_embedder_data_vtable_destroy,
        delete: shared_ptr_emplace_module_embedder_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_module_embedder_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_module_embedder_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_destroy(p0: *mut __shared_ptr_emplace<AsyncHooksWrap>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable_delete(p0: *mut __shared_ptr_emplace<AsyncHooksWrap>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_async_hooks_wrap_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_ASYNC_HOOKS_WRAP_VTABLE: rt::Const<
    (rt::VTable<SharedPtrEmplaceVtable<AsyncHooksWrap>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable_delete(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_delayed_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DelayedTaskRunner>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DELAYED_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DelayedTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    (*p0).destroy();
    rt::operator_delete_aligned(Ptr::new(p0 as *mut rt::c_void), 64usize);
}
unsafe extern "C" fn shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<PAInSandboxAllocator>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_PA_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<PAInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<PAInSandboxAllocator> {
        destroy: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_pa_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_pa_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_worker_vtable_destroy(p0: *mut __shared_ptr_emplace<Worker>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_worker_vtable_delete(p0: *mut __shared_ptr_emplace<Worker>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<Worker>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<Worker>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_worker_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<Worker>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_WORKER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<Worker>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    __args: Ptr<Isolate>,
    __args_2: Ptr<i8>,
) -> shared_ptr<Worker> {
    rt::object!(guard = AllocationGuardWorker::construct_allocator(__alloc, 1));
    guard.__get().construct(__alloc, __args, __args_2);
    let control_block = guard.__release_ptr();
    shared_ptr::__create_with_control_block_2(control_block.__get_elem(), control_block)
}

pub unsafe fn allocate_shared(__a: allocator<Worker>, __args: Ptr<Isolate>, __args_2: Ptr<i8>) -> shared_ptr<Worker> {
    __allocate_shared_impl(__a, __args, __args_2)
}

pub unsafe fn make_shared(__args: Ptr<Isolate>, __args_2: Ptr<i8>) -> shared_ptr<Worker> {
    allocate_shared(rt::zeroed!(allocator<Worker>), __args, __args_2)
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: Ptr<allocator<pair<string, Ptr<Counter>>>>,
    __first1: __hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>,
    __last1: __hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>,
    mut __first2: Ptr<pair<string, Ptr<Counter>>>,
) -> Ptr<pair<string, Ptr<Counter>>> {
    let mut destruct_first = __first2;
    rt::local!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>, mut guard = __make_exception_guard::<AllocatorDestroyRangeReverseStringPairCounter, __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringPairCounter>>(AllocatorDestroyRangeReverseStringPairCounter::new(__alloc, destruct_first.p(), __first2.p())));
    while !eq(__first1, __last1) {
        allocator_traits::<allocator<pair<string, Ptr<Counter>>>>::construct_string_basic_string(
            *__alloc,
            __first2,
            __first1.deref(),
        );
        __first1.inc();
        __first2 = __first2.add(1);
    }
    guard.__complete();
    __first2
}

impl default_delete<D8WasmAsyncResolvePromiseTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<D8WasmAsyncResolvePromiseTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CheckMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CheckMessageFromWorkerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CleanUpWorkerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CleanUpWorkerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CompileSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CompileSourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DelayedIdleTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DelayedIdleTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DelayedJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DelayedJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DelayedTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DelayedTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DelayedTasksPlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DelayedTasksPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DummySourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DummySourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FileSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FileSourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<OnMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OnMessageFromWorkerTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PredictablePlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PredictablePlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SerializationData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SerializationData>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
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

impl default_delete<V8InspectorChannel> {
    #[inline]
    pub unsafe fn call_v8_inspector_channel(self, __ptr: Ptr<V8InspectorChannel>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl unique_ptr<u8, DataDeleter> {
    #[inline]
    pub unsafe fn reset(&self, __p: Ptr<u8>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            DataDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>>) {
        <unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>> => HashNodeF64, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>>) {
        <unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCounter, __hash_node_destructor<allocator<HashNodeCounter>>> => HashNodeCounter, |this| this.arrow());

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
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>> => HashNodeStringBasicStringModule, |this| this.arrow());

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
        <unique_ptr_2<HashNodeDelayedTaskRunner, __hash_node_destructor<allocator<HashNodeDelayedTaskRunner>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeDelayedTaskRunner, __hash_node_destructor<allocator<HashNodeDelayedTaskRunner>>> => HashNodeDelayedTaskRunner, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>>) {
        <unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeVoidVoid, __hash_node_destructor<allocator<HashNodeVoidVoid>>> => HashNodeVoidVoid, |this| this.arrow());

impl rt::Destroy for UniquePtrWorkerHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerHashNode) { UniquePtrWorkerHashNode::destroy_3(&*this) }
}

rt::leads!(UniquePtrWorkerHashNode => __hash_node<shared_ptr<Worker>, shared_ptr<Worker>>, |this| this.arrow());

impl rt::Destroy for UniquePtrDynamicImportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDynamicImportData) { UniquePtrDynamicImportData::destroy(&*this) }
}

rt::leads!(UniquePtrDynamicImportData => __hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringPairValueTypeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeModule) {
        UniquePtrStringPairValueTypeModule::destroy(&*this)
    }
}

rt::leads!(UniquePtrStringPairValueTypeModule => __tree_node<ValueTypeModuleString, PairStringPairConstModule>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringPairValueTypeObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeObject) {
        UniquePtrStringPairValueTypeObject::destroy(&*this)
    }
}

rt::leads!(UniquePtrStringPairValueTypeObject => __tree_node<ValueTypeObject, PairStringPairConstObject>, |this| this.arrow());

impl rt::Destroy for UniquePtrStringPairValueTypeCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringPairValueTypeCachedData) {
        UniquePtrStringPairValueTypeCachedData::destroy(&*this)
    }
}

rt::leads!(UniquePtrStringPairValueTypeCachedData => __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>, |this| this.arrow());

impl rt::Destroy for UniquePtrWorkerValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerValueType) { UniquePtrWorkerValueType::destroy(&*this) }
}

rt::leads!(UniquePtrWorkerValueType => __tree_node<ValueTypeContext, PairWorkerConst>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>,
    ) {
        <unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeTimeTicks, __tree_node_destructor<allocator<TreeNodeTimeTicks>>> => TreeNodeTimeTicks, |this| this.arrow());

impl rt::Destroy for UniquePtrIsolateValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateValueType) { UniquePtrIsolateValueType::destroy(&*this) }
}

rt::leads!(UniquePtrIsolateValueType => __tree_node<ValueTypeFunction, PairIsolateConstFunction>, |this| this.arrow());

impl rt::Destroy for UniquePtrWorkerTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerTreeNode) { UniquePtrWorkerTreeNode::destroy(&*this) }
}

rt::leads!(UniquePtrWorkerTreeNode => __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>, |this| this.arrow());

impl rt::Destroy for unique_ptr<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>>,
    ) {
        unique_ptr::<D8WasmAsyncResolvePromiseTask, default_delete<D8WasmAsyncResolvePromiseTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for UniquePtrAsyncContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncContext) { UniquePtrAsyncContext::destroy(&*this) }
}

impl rt::Destroy for unique_ptr<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>>) {
        unique_ptr::<CheckMessageFromWorkerTask, default_delete<CheckMessageFromWorkerTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>>) {
        unique_ptr::<CleanUpWorkerTask, default_delete<CleanUpWorkerTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CompileSourceStream, default_delete<CompileSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CompileSourceStream, default_delete<CompileSourceStream>>) {
        unique_ptr::<CompileSourceStream, default_delete<CompileSourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>) {
        unique_ptr::<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DelayedIdleTask, default_delete<DelayedIdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedIdleTask, default_delete<DelayedIdleTask>>) {
        unique_ptr::<DelayedIdleTask, default_delete<DelayedIdleTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DelayedJob, default_delete<DelayedJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedJob, default_delete<DelayedJob>>) {
        unique_ptr::<DelayedJob, default_delete<DelayedJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DelayedTask, default_delete<DelayedTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DelayedTask, default_delete<DelayedTask>>) {
        unique_ptr::<DelayedTask, default_delete<DelayedTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DummySourceStream, default_delete<DummySourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DummySourceStream, default_delete<DummySourceStream>>) {
        unique_ptr::<DummySourceStream, default_delete<DummySourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FileSourceStream, default_delete<FileSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FileSourceStream, default_delete<FileSourceStream>>) {
        unique_ptr::<FileSourceStream, default_delete<FileSourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>>) {
        unique_ptr::<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<PredictablePlatform, default_delete<PredictablePlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PredictablePlatform, default_delete<PredictablePlatform>>) {
        unique_ptr::<PredictablePlatform, default_delete<PredictablePlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SerializationData, default_delete<SerializationData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SerializationData, default_delete<SerializationData>>) {
        unique_ptr::<SerializationData, default_delete<SerializationData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>) {
        unique_ptr::<SetTimeoutTask, default_delete<SetTimeoutTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>>) {
        unique_ptr::<RandomNumberGenerator, default_delete<RandomNumberGenerator>>::destroy_2(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_with_args_0(
    __args: Ptr<unique_ptr<Platform, default_delete<Platform>>>,
) -> unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>> {
    let p = rt::operator_new(size_of::<DelayedTasksPlatform>()).cast::<DelayedTasksPlatform>();
    p.construct(unique_ptr::new_move(__args));
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_isize(
    __args: Ptr<unique_ptr<Platform, default_delete<Platform>>>,
    __args_2: Ptr<isize>,
) -> unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>> {
    let p = rt::operator_new(size_of::<DelayedTasksPlatform>()).cast::<DelayedTasksPlatform>();
    p.construct_with_random_seed(unique_ptr::new_move(__args), *__args_2);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_with_args_context(
    __args: Ptr<Isolate>,
    __args_2: Local<Context>,
    __args_3: Local<Function>,
    __args_4: Ptr<unique_ptr<SerializationData, default_delete<SerializationData>>>,
) -> unique_ptr<OnMessageFromWorkerTask, default_delete<OnMessageFromWorkerTask>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<OnMessageFromWorkerTask>()).cast::<OnMessageFromWorkerTask>(),
        OnMessageFromWorkerTask::new(
            __args,
            __args_2,
            Local::from_local_function(__args_3),
            unique_ptr::new_move(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique() -> unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>> {
    let p = rt::operator_new(size_of::<RandomNumberGenerator>()).cast::<RandomNumberGenerator>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_isize(
    seed: isize,
) -> unique_ptr<RandomNumberGenerator, default_delete<RandomNumberGenerator>> {
    let p = rt::operator_new(size_of::<RandomNumberGenerator>()).cast::<RandomNumberGenerator>();
    p.construct_with_seed(seed);
    unique_ptr::with_ptr(p)
}
