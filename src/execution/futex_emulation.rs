// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{New, just};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Task, TaskRunner, TaskVtable};
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::memory::{default_delete, eq_unique_ptr, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::optional_2;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_111_VALUE, SOURCE_LOCATION_IMPL_606_VALUE, SOURCE_LOCATION_IMPL_622_VALUE, source_location,
};
use crate::lib::tree::{TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, __tree_iterator};
use crate::lib::utility::{make_pair, pair};
use crate::opaque::__value_type;
use crate::src::api::api::Utils;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_map::{SmallMapHeadAndTailIsolate, SmallMapHeadAndTailVoid};
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::memory::{
    make_unique_async_waiter_timeout_task, make_unique_resolve_async_waiter_promises_task,
    make_unique_with_args_async_state,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::execution::vm_state::VMState;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_exception_hole_object;
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_wasm::WaitWasmManagedObject;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager, TryAbortResult};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitListNode {
    pub cond: ConditionVariable,
    /// prev and next are protected by `get_wait_list()::mutex()`.
    pub prev: Ptr<FutexWaitListNode>,
    pub next: Ptr<FutexWaitListNode>,
    /// The memory location the FutexWaitListNode is waiting on. Equals
    /// backing_store->buffer_start() + wait_addr at FutexWaitListNode creation
    /// time. This address is used find the node in the per-location list, or to
    /// remove it.
    /// Note that during an async wait the BackingStore might get deleted while
    /// this node is alive.
    pub wait_location: Ptr<rt::c_void>,
    /// waiting is std::atomic<bool> to allow safe relaxed reads outside mutex
    /// locks.
    pub waiting: AtomicBool,
    pub interrupted: bool,
    /// in_sync_wait tracks whether the isolate thread is executing inside a
    /// wait_sync scope. Modified exclusively by the isolate thread itself.
    pub in_sync_wait: bool,
    /// State used for an async wait; nullptr on sync waits.
    pub async_state: unique_ptr<AsyncState, default_delete<AsyncState>>,
}

impl FutexWaitListNode {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.async_state.destroy::<(), (), (), ()>();
        self.cond.destroy();
    }
}

/// Async wait requires substantially more information than synchronous wait.
/// Hence store that additional information in a heap-allocated struct to make
/// it more obvious that this will only be needed for the async case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncState {
    pub isolate_for_async_waiters: Ptr<Isolate>,
    pub task_runner: shared_ptr<TaskRunner>,
    /// The backing store on which we are waiting might die in an async wait.
    /// We keep a weak_ptr to verify during a wake operation that the original
    /// backing store is still mapped to that address.
    pub backing_store: weak_ptr<BackingStore>,
    /// Weak Global handle. Must not be synchronously resolved by a non-owner
    /// Isolate.
    pub promise: Global<Promise>,
    /// Weak Global handle.
    pub native_context: Global<Context>,
    /// If timeout_time is base::TimeTicks(), this async waiter doesn't have a
    /// timeout or has already been notified. Values other than base::TimeTicks()
    /// are used for async waiters with an active timeout.
    pub timeout_time: TimeTicks,
    /// The task ID of the timeout task.
    pub timeout_task_id: usize,
    /// True if the node is ready to be deleted (has to happen on the main
    /// thread).
    pub waiting_for_main_thread_cleanup: bool,
}

impl AsyncState {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        mut task_runner: shared_ptr<TaskRunner>,
        mut backing_store: weak_ptr<BackingStore>,
        promise: Ptr<Global<Promise>>,
        native_context: Ptr<Global<Context>>,
    ) {
        let _task_runner = rt::guard(task_runner.p());
        let _backing_store = rt::guard(backing_store.p());
        self.m().isolate_for_async_waiters = isolate;
        self.m().task_runner = shared_ptr::new_move(task_runner.p());
        self.m().backing_store = weak_ptr::new_move(backing_store.p());
        self.promise.construct_move(promise);
        self.native_context.construct_move(native_context);
        self.m().timeout_time = TimeTicks::new();
        self.m().timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
        self.m().waiting_for_main_thread_cleanup = false;
        // DCHECK(this->promise.IsWeak());
        // DCHECK(this->native_context.IsWeak());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Assert that the timeout task was cancelled.
        rt::dcheck!(CancelableTaskManager::INVALID_TASK_ID == self.timeout_task_id);
        self.native_context.destroy();
        self.promise.destroy();
        self.backing_store.destroy();
        self.task_runner.destroy();
    }
}

impl FutexWaitListNode {
    /// Create a sync FutexWaitListNode.
    #[inline]
    pub unsafe fn construct(&self) {
        self.cond.construct();
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
        self.m().wait_location = Ptr::null();
        self.m().waiting = AtomicBool::from_value(false);
        self.m().interrupted = false;
        self.m().in_sync_wait = false;
        self.m().async_state = unique_ptr::<AsyncState, default_delete<AsyncState>>::new();
    }

    #[inline]
    pub unsafe fn is_async(&self) -> bool { !eq_unique_ptr(self.async_state, Ptr::null()) }

    #[inline]
    pub unsafe fn is_in_sync_wait(&self) -> bool { self.in_sync_wait }

    #[inline]
    pub unsafe fn set_in_sync_wait(&self, v: bool) { self.m().in_sync_wait = v; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexManagedObjectWaitList {
    pub head: Ptr<FutexWaitListNode>,
    pub tail: Ptr<FutexWaitListNode>,
}

impl FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn new() -> Self { Self { head: Ptr::null(), tail: Ptr::null() } }

    #[inline]
    pub unsafe fn add_node(&self, node: Ptr<FutexWaitListNode>) {
        if self.head.is_null() {
            rt::dcheck!(self.tail.is_null());
            self.m().tail = node;
            self.m().head = self.tail;
        } else {
            rt::dcheck!(!self.tail.is_null());
            self.tail.m().next = node;
            node.m().prev = self.tail;
            node.m().next = Ptr::null();
            self.m().tail = node;
        }
    }

    #[inline]
    pub unsafe fn remove_node(&self, node: Ptr<FutexWaitListNode>) {
        // DCHECK(node_is_on_list(node, head));
        if !node.prev.is_null() {
            node.prev.m().next = node.next;
        } else {
            rt::dcheck!(node == self.head);
            self.m().head = node.next;
        }
        if !node.next.is_null() {
            node.next.m().prev = node.prev;
        } else {
            rt::dcheck!(node == self.tail);
            self.m().tail = node.prev;
        }
        node.m().next = Ptr::null();
        node.m().prev = Ptr::null();
    }
}

rt::forward!(FutexManagedObjectWaitList as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexEmulation {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WaitMode {
    Sync = 0,
    Async,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FutexEmulationCallType {
    IsNotWasm = 0,
    IsWasm,
}

impl FutexEmulation {
    /// Pass to wake() to wake all waiters.
    pub const WAKE_ALL: u32 = u32::MAX;

    pub unsafe fn wake_plain(p0: *mut rt::c_void, p1: u32) -> i32 { Self::wake(Ptr::new(p0), p1) }
}

/// A {FutexWaitList} manages all contexts waiting (synchronously or
/// asynchronously) on any address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitList {
    /// `mutex` protects the composition of the fields below (i.e. no elements may
    /// be added or removed without holding this mutex), as well as the `waiting`
    /// and `interrupted` fields for each individual list node that is currently
    /// part of the list. It must be the mutex used together with the `cond`
    /// condition variable of such nodes.
    pub mutex: Mutex,
    /// Location inside a shared buffer -> linked list of Nodes waiting on that
    /// location.
    /// As long as the map does not grow beyond 16 entries, there is no dynamic
    /// allocation and deallocation happening in wait or wake, which reduces the
    /// time spend in the critical section.
    pub location_lists: SmallMapHeadAndTailVoid,
    /// Isolate* -> linked list of Nodes which are waiting for their Promises to
    /// be resolved.
    pub isolate_promises_to_resolve: SmallMapHeadAndTailIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeadAndTail {
    pub head: Ptr<FutexWaitListNode>,
    pub tail: Ptr<FutexWaitListNode>,
}

impl FutexWaitList {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.location_lists.construct();
        self.m().isolate_promises_to_resolve = SmallMapHeadAndTailIsolate::new();
    }

    #[inline]
    pub unsafe fn to_wait_location(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> Ptr<rt::c_void> {
        // DCHECK_LT(addr, array_buffer->get_byte_length());
        // Use the cheaper JSArrayBuffer::backing_store() accessor, but DCHECK that
        // it matches the start of the JSArrayBuffer::get_backing_store().
        // DCHECK_EQ(array_buffer->backing_store(), array_buffer->get_backing_store()->buffer_start());
        array_buffer.backing_store().cast::<u8>().add(addr).cast()
    }

    #[inline]
    // DCHECK_LT(addr, backing_store->byte_length());
    pub unsafe fn to_wait_location_backing_store(backing_store: Ptr<BackingStore>, addr: usize) -> Ptr<rt::c_void> {
        backing_store.buffer_start().cast::<u8>().add(addr).cast()
    }

    /// Deletes "node" and returns the next node of its list.
    #[inline]
    pub unsafe fn delete_async_waiter_node(node: Ptr<FutexWaitListNode>) -> Ptr<FutexWaitListNode> {
        rt::dcheck!(node.is_async());
        // DCHECK_NOT_NULL(node->async_state->isolate_for_async_waiters);
        let next = node.next;
        if !node.prev.is_null() {
            node.prev.m().next = next;
        }
        if !next.is_null() {
            next.m().prev = node.prev;
        }
        if !node.is_null() {
            node.destroy();
            rt::operator_delete(node.cast::<rt::c_void>());
        }
        next
    }

    #[inline]
    pub unsafe fn delete_nodes_for_isolate(
        isolate: Ptr<Isolate>,
        head: Ptr<Ptr<FutexWaitListNode>>,
        tail: Ptr<Ptr<FutexWaitListNode>>,
    ) {
        // For updating head & tail once we've iterated all nodes.
        let mut new_head: Ptr<FutexWaitListNode> = Ptr::null();
        let mut new_tail: Ptr<FutexWaitListNode> = Ptr::null();
        let mut node = *head;
        while !node.is_null() {
            if node.is_async() && node.async_state.isolate_for_async_waiters == isolate {
                node.async_state.m().timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
                node = Self::delete_async_waiter_node(node);
            } else {
                if new_head.is_null() {
                    new_head = node;
                }
                new_tail = node;
                node = node.next;
            }
        }
        *head.m() = new_head;
        *tail.m() = new_tail;
    }

    #[inline]
    pub unsafe fn mutex(&self) -> Ptr<Mutex> { self.mutex.p() }
}

pub unsafe fn get_wait_list() -> Ptr<FutexWaitList> {
    // {get_wait_list} returns the lazily initialized global wait list.
    if GET_WAIT_LIST_OBJECT_GUARD.begin() {
        GET_WAIT_LIST_OBJECT.p().construct_futex_wait_list();
        GET_WAIT_LIST_OBJECT_GUARD.end();
    }
    GET_WAIT_LIST_OBJECT.p().get()
}

/// {get_wait_list} returns the lazily initialized global wait list.
pub static GET_WAIT_LIST_OBJECT: rt::Global<LeakyObject<FutexWaitList>> = rt::Global::zeroed();

pub static GET_WAIT_LIST_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl FutexWaitListNode {
    /// Returns false if the cancelling failed, true otherwise.
    pub unsafe fn cancel_timeout_task(&self) -> bool {
        rt::dcheck!(self.is_async());
        if self.async_state.timeout_task_id == CancelableTaskManager::INVALID_TASK_ID {
            return true;
        }
        let cancelable_task_manager = self.async_state.isolate_for_async_waiters.cancelable_task_manager();
        let return_value = cancelable_task_manager.try_abort(self.async_state.timeout_task_id);
        self.async_state.m().timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
        !matches!(return_value, TryAbortResult::TaskRunning)
    }

    pub unsafe fn notify_wake(&self) {
        rt::dcheck!(!self.is_async());
        // Lock the global mutex before notifying. We know that the mutex
        // will have been unlocked if we are currently waiting on the condition
        // variable. The mutex will not be locked if FutexEmulation::wait hasn't
        // locked it yet. In that case, we set the interrupted
        // flag to true, which will be tested after the mutex locked by a future wait.
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(get_wait_list().mutex()));
        // Set the flag first so a woken thread will see it set.
        self.m().interrupted = true;
        // if not waiting, this will not have any effect.
        self.cond.notify_one();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(ResolveAsyncWaiterPromisesTask, base: CancelableTask);

impl ResolveAsyncWaiterPromisesTask {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ResolveAsyncWaiterPromisesTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE, 1));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(&self) { FutexEmulation::resolve_async_waiter_promises(self.isolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTaskVtable {
    pub destroy: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub delete: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub run: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub run_internal: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE: rt::Const<(
    rt::VTable<ResolveAsyncWaiterPromisesTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ResolveAsyncWaiterPromisesTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
                    .cast::<ResolveAsyncWaiterPromisesTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
                    .cast::<ResolveAsyncWaiterPromisesTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTask {
    pub base: CancelableTask,
    pub node: Ptr<FutexWaitListNode>,
}

rt::derives!(AsyncWaiterTimeoutTask, base: CancelableTask);

impl AsyncWaiterTimeoutTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncWaiterTimeoutTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, cancelable_task_manager: Ptr<CancelableTaskManager>, node: Ptr<FutexWaitListNode>) {
        CancelableTask::construct_from_cancelable_task_manager(self, cancelable_task_manager);
        self.m().vptr = Ptr::new(rt::table!(ASYNC_WAITER_TIMEOUT_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(ASYNC_WAITER_TIMEOUT_TASK_VTABLE, 1));
        self.m().node = node;
    }

    #[inline]
    pub unsafe fn run_internal(&self) { FutexEmulation::handle_async_waiter_timeout(self.node); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub delete: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub run: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub run_internal: unsafe fn(*mut AsyncWaiterTimeoutTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static ASYNC_WAITER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncWaiterTimeoutTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncWaiterTimeoutTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncWaiterTimeoutTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
                    .cast::<AsyncWaiterTimeoutTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
                    .cast::<AsyncWaiterTimeoutTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl FutexEmulation {
    pub unsafe fn notify_async_waiter(node: Ptr<FutexWaitListNode>) {
        rt::dcheck!(node.is_async());
        // This function can run in any thread.

        let wait_list = get_wait_list();
        // Nullify the timeout time; this distinguishes timed out waiters from
        // woken up ones.
        node.async_state.m().timeout_time = TimeTicks::new();
        wait_list.remove_node(node);
        // Schedule a task for resolving the Promise. It's still possible that the
        // timeout task runs before the promise resolving task. In that case, the
        // timeout task will just ignore the node.
        let isolate_map = wait_list.isolate_promises_to_resolve.p();
        let it = isolate_map.find(node.async_state.isolate_for_async_waiters.p());
        if it.eq::<__tree_iterator<__value_type<Ptr<Isolate>, HeadAndTail>, Ptr<TreeNodeHeadAndTailIsolate>>>(
            isolate_map.end(),
        ) {
            // This Isolate doesn't have other Promises to resolve at the moment.
            isolate_map.insert(Ptr::to(&mut pair::from_pair_5(Ptr::to(&mut make_pair::<
                Ptr<Ptr<Isolate>>,
                HeadAndTail,
                _,
                _,
                Ptr<Isolate>,
                HeadAndTail,
            >(
                node.async_state.isolate_for_async_waiters,
                HeadAndTail { head: node, tail: node },
            )))));
            rt::scoped!(unique_ptr<ResolveAsyncWaiterPromisesTask, default_delete<ResolveAsyncWaiterPromisesTask>>, task = make_unique_resolve_async_waiter_promises_task(node.async_state.isolate_for_async_waiters));
            node.async_state.task_runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_resolve_async_waiter_promises_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() }),
            );
        } else {
            // Add this Node into the existing list.
            node.m().prev = it.arrow().second.tail;
            it.arrow().second.tail.m().next = node;
            it.arrow().m().second.tail = node;
        }
    }
}

impl FutexWaitList {
    pub unsafe fn add_node(&self, node: Ptr<FutexWaitListNode>) {
        rt::dcheck!(node.prev.is_null());
        rt::dcheck!(node.next.is_null());
        let pair { first: it, second: inserted } = self
            .location_lists
            .insert(Ptr::to(&mut pair::with_u1(node.wait_location, HeadAndTail { head: node, tail: node })));
        if !inserted {
            it.arrow().second.tail.m().next = node;
            node.m().prev = it.arrow().second.tail;
            it.arrow().m().second.tail = node;
        }
        self.verify();
    }

    pub unsafe fn remove_node(&self, node: Ptr<FutexWaitListNode>) {
        if node.prev.is_null() && node.next.is_null() {
            // If the node was the last one on its list, delete the whole list.
            self.location_lists.erase_void(node.wait_location.p());
        // DCHECK_EQ(1, erased);
        } else if !node.prev.is_null() && !node.next.is_null() {
            // If we have both a successor and a predecessor, skip the lookup in the
            // list and just update those two nodes directly.
            node.prev.m().next = node.next;
            node.next.m().prev = node.prev;
            node.m().next = Ptr::null();
            node.m().prev = Ptr::null();
        } else {
            // Otherwise we have to lookup in the list to find the head and tail
            // pointers.
            let it = self.location_lists.find(node.wait_location.p());
            // DCHECK_NE(location_lists.end(), it);
            // DCHECK(node_is_on_list(node, it->second.head));
            if !node.prev.is_null() {
                rt::dcheck!(node.next.is_null());
                node.prev.m().next = Ptr::null();
                // DCHECK_EQ(node, it->second.tail);
                it.arrow().m().second.tail = node.prev;
                node.m().prev = Ptr::null();
            } else {
                // DCHECK_EQ(node, it->second.head);
                it.arrow().m().second.head = node.next;
                rt::dcheck!(!node.next.is_null());
                node.next.m().prev = Ptr::null();
                node.m().next = Ptr::null();
            }
        }
        self.verify();
    }
}

impl WaitReturnValue {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: i32) -> Option<Self> {
        if number < Self::Ok as i32 || number > Self::TimedOut as i32 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WaitReturnValue {
    Ok = 0,
    NotEqualValue = 1,
    TimedOut = 2,
}

pub unsafe fn wait_js_translate_return(isolate: Ptr<Isolate>, res: TaggedObject) -> TaggedObject {
    if is_smi_object(res) {
        let val = Smi::to_int(res);
        match WaitReturnValue::try_from_raw(val) {
            Some(WaitReturnValue::Ok) => {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).ok_string().base.base.base);
            }
            Some(WaitReturnValue::NotEqualValue) => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).not_equal_string().base.base.base,
                );
            }
            Some(WaitReturnValue::TimedOut) => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).timed_out_string().base.base.base,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }
    res
}

impl FutexEmulation {
    /// Check that array_buffer[addr] == value, and return "not-equal" if not. If
    /// they are equal, block execution on |isolate|'s thread until woken via
    /// |wake|, or when the time given in |rel_timeout_ms| elapses. Note that
    /// |rel_timeout_ms| can be Infinity.
    /// If woken, return "ok", otherwise return "timed-out". The initial check and
    /// the decision to wait happen atomically.
    pub unsafe fn wait_js32(
        isolate: Ptr<Isolate>,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        rel_timeout_ms: f64,
    ) -> TaggedObject {
        let res =
            Self::wait(isolate, mode, array_buffer, addr, value, rel_timeout_ms, FutexEmulationCallType::IsNotWasm);
        wait_js_translate_return(isolate, res)
    }

    /// An version of wait_js32 for int64_t values.
    pub unsafe fn wait_js64(
        isolate: Ptr<Isolate>,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        rel_timeout_ms: f64,
    ) -> TaggedObject {
        let res =
            Self::wait(isolate, mode, array_buffer, addr, value, rel_timeout_ms, FutexEmulationCallType::IsNotWasm);
        wait_js_translate_return(isolate, res)
    }

    pub unsafe fn wait_wasm32(
        isolate: Ptr<Isolate>,
        backing_store: Ptr<BackingStore>,
        addr: usize,
        value: i32,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let wait_location = FutexWaitList::to_wait_location_backing_store(backing_store, addr);
        Self::wait_sync(
            isolate,
            wait_location,
            value,
            rel_timeout_ns >= 0,
            rel_timeout_ns,
            FutexEmulationCallType::IsWasm,
        )
    }

    pub unsafe fn wait_wasm64(
        isolate: Ptr<Isolate>,
        backing_store: Ptr<BackingStore>,
        addr: usize,
        value: isize,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let wait_location = FutexWaitList::to_wait_location_backing_store(backing_store, addr);
        Self::wait_sync(
            isolate,
            wait_location,
            value,
            rel_timeout_ns >= 0,
            rel_timeout_ns,
            FutexEmulationCallType::IsWasm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSyncWaitScope {
    pub node: Ptr<FutexWaitListNode>,
}

impl InSyncWaitScope {
    #[inline]
    pub unsafe fn new(node: Ptr<FutexWaitListNode>) -> Self {
        let this = Self { node };
        rt::dcheck!(!this.node.is_in_sync_wait());
        this.node.set_in_sync_wait(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.node.is_in_sync_wait());
        self.node.set_in_sync_wait(false);
    }
}

impl rt::Destroy for InSyncWaitScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSyncWaitScope) { InSyncWaitScope::destroy(&*this) }
}

impl FutexEmulation {
    pub unsafe fn wait_wasm_managed_object<T: Copy>(
        isolate: Ptr<Isolate>,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: T,
        rel_timeout_ns: isize,
    ) -> TaggedObject
    where
        Self: WaitSyncImplFutexManagedObjectWaitList<T>,
    {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let node = isolate.futex_wait_list_node();
        if node.is_in_sync_wait() {
            return isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::AtomicsOperationNotAllowed,
                            isolate.factory().new_string_from_ascii_checked(c"Atomics.wait".p(), AllocationType::Young),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.add(rel_timeout);
        }
        rt::scoped!(ManagedPtr<FutexManagedObjectWaitList>, wait_list = waitqueue.ptr());
        rt::scoped!(
            NoGarbageCollectionMutexGuard,
            lock_guard = NoGarbageCollectionMutexGuard::new(get_wait_list().mutex())
        );
        let loaded_control_value =
            Ptr::new(object.arrow().address().wrapping_add(offset as usize) as *mut atomic<T, __atomic_base<T>>)
                .load(MEMORY_ORDER_SEQ_CST);
        <Self as WaitSyncImplFutexManagedObjectWaitList<T>>::wait_sync_impl(
            isolate,
            wait_list.raw(),
            node,
            lock_guard.p(),
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional_2::<Ptr<rt::c_void>>::new(),
        )
        .deref_object()
    }

    pub unsafe fn wait<T: Copy>(
        isolate: Ptr<Isolate>,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: T,
        rel_timeout_ms: f64,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject
    where
        Self: WaitSyncImpl<T> + WaitAsync<T>,
    {
        // DCHECK_LT(addr, array_buffer->get_byte_length());
        let mut use_timeout = rel_timeout_ms != f64::INFINITY;
        let mut rel_timeout_ns: isize = -1;
        if use_timeout {
            // Convert to nanoseconds.
            let timeout_ns = rel_timeout_ms
                * TimeConstants::NANOSECONDS_PER_MICROSECOND as f64
                * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64;
            if timeout_ns > isize::MAX as f64 {
                // 2**63 nanoseconds is 292 years. Let's just treat anything greater as
                // infinite.
                use_timeout = false;
            } else {
                rel_timeout_ns = rt::f64_to_isize(timeout_ns);
            }
        }
        if matches!(mode, WaitMode::Sync) {
            return Self::wait_sync(
                isolate,
                FutexWaitList::to_wait_location(array_buffer.deref(), addr),
                value,
                use_timeout,
                rel_timeout_ns,
                call_type,
            );
        }
        // DCHECK_EQ(mode, WaitMode::Async);
        <Self as WaitAsync<T>>::wait_async(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }

    pub unsafe fn wait_sync<T: Copy>(
        isolate: Ptr<Isolate>,
        wait_location: Ptr<rt::c_void>,
        value: T,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject
    where
        Self: WaitSyncImpl<T>,
    {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let wait_list = get_wait_list();
        let node = isolate.futex_wait_list_node();
        if node.is_in_sync_wait() {
            return isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::AtomicsOperationNotAllowed,
                            isolate.factory().new_string_from_ascii_checked(c"Atomics.wait".p(), AllocationType::Young),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.add(rel_timeout);
        }
        rt::scoped!(NoGarbageCollectionMutexGuard, lock_guard = NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
        let p = wait_location.cast::<atomic<T, __atomic_base<T>>>();
        let loaded_value = p.load(MEMORY_ORDER_SEQ_CST);
        <Self as WaitSyncImpl<T>>::wait_sync_impl(
            isolate,
            wait_list,
            node,
            lock_guard.p(),
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            optional_2::from_value_2(wait_location),
        )
        .deref_object()
    }

    pub unsafe fn wait_wasm_managed_object_object(
        isolate: Ptr<Isolate>,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: TaggedObject,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let node = isolate.futex_wait_list_node();
        if node.is_in_sync_wait() {
            return isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::AtomicsOperationNotAllowed,
                            isolate.factory().new_string_from_ascii_checked(c"Atomics.wait".p(), AllocationType::Young),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.add(rel_timeout);
        }
        rt::scoped!(ManagedPtr<FutexManagedObjectWaitList>, wait_list = waitqueue.ptr());
        rt::scoped!(
            NoGarbageCollectionMutexGuard,
            lock_guard = NoGarbageCollectionMutexGuard::new(get_wait_list().mutex())
        );
        let loaded_control_value = <TaggedField<Object>>::seq_cst_load(object, offset);
        Self::wait_sync_impl_object(
            isolate,
            wait_list.raw(),
            node,
            lock_guard.p(),
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional_2::new(),
        )
        .deref_object()
    }
}

pub trait WaitSyncImplFutexManagedObjectWaitList<T>: Sized {
    unsafe fn wait_sync_impl(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexManagedObjectWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: T,
        loaded_value: T,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>>;
}

rt::forward!(FutexEmulation as WaitWasmManagedObject<i32>: wait_wasm_managed_object(isolate: Ptr<Isolate>, object: TaggedHeapObject, offset: i32, waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>, expected_value: i32, rel_timeout_ns: isize) -> TaggedObject = Self::wait_wasm_managed_object::<i32>);
rt::forward!(FutexEmulation as WaitWasmManagedObject<isize>: wait_wasm_managed_object(isolate: Ptr<Isolate>, object: TaggedHeapObject, offset: i32, waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>, expected_value: isize, rel_timeout_ns: isize) -> TaggedObject = Self::wait_wasm_managed_object::<isize>);
rt::forward!(FutexEmulation as WaitWasmManagedObject<TaggedObject>: wait_wasm_managed_object(isolate: Ptr<Isolate>, object: TaggedHeapObject, offset: i32, waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>, expected_value: TaggedObject, rel_timeout_ns: isize) -> TaggedObject = Self::wait_wasm_managed_object_object);

pub trait WaitAsync<T>: Sized {
    unsafe fn wait_async(
        isolate: Ptr<Isolate>,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: T,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject;
}

pub trait WaitSyncImpl<T>: Sized {
    unsafe fn wait_sync_impl(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: T,
        loaded_value: T,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>>;
}

impl FutexEmulation {
    pub unsafe fn wait_sync_impl_i32_futex_managed_object_wait_list(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexManagedObjectWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!node->IsWaiting());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            node.m().wait_location = *wait_location.deref_mut();
        }
        node.waiting.assign(true);
        wait_list.add_node(node);
        loop {
            if node.interrupted {
                // Reset the interrupted flag while still holding the mutex.
                node.m().interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                lock_guard.unlock();
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to wait_for(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
                lock_guard.lock();
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<Object, _, Handle<Object>>(interrupt_object, isolate);
                    break;
                }
            }
            if node.interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // We were woken via Wake.
                result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.sub(current_time);
                // DCHECK_GE(time_until_timeout.in_microseconds(), 0);
                node.cond.wait_for(get_wait_list().mutex(), time_until_timeout.p());
            } else {
                node.cond.wait(get_wait_list().mutex());
            }
            // Spurious wakeup, interrupt or timeout.
        }
        node.waiting.assign(false);
        wait_list.remove_node(node);
        result
    }

    pub unsafe fn wait_sync_impl_isize_futex_managed_object_wait_list(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexManagedObjectWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!node->IsWaiting());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            node.m().wait_location = *wait_location.deref_mut();
        }
        node.waiting.assign(true);
        wait_list.add_node(node);
        loop {
            if node.interrupted {
                // Reset the interrupted flag while still holding the mutex.
                node.m().interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                lock_guard.unlock();
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to wait_for(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
                lock_guard.lock();
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<Object, _, Handle<Object>>(interrupt_object, isolate);
                    break;
                }
            }
            if node.interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // We were woken via Wake.
                result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.sub(current_time);
                // DCHECK_GE(time_until_timeout.in_microseconds(), 0);
                node.cond.wait_for(get_wait_list().mutex(), time_until_timeout.p());
            } else {
                node.cond.wait(get_wait_list().mutex());
            }
            // Spurious wakeup, interrupt or timeout.
        }
        node.waiting.assign(false);
        wait_list.remove_node(node);
        result
    }

    pub unsafe fn wait_sync_impl_object(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexManagedObjectWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: TaggedObject,
        loaded_value: TaggedObject,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!node->IsWaiting());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if loaded_value.ne(value.base) {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            node.m().wait_location = *wait_location.deref_mut();
        }
        node.waiting.assign(true);
        wait_list.add_node(node);
        loop {
            if node.interrupted {
                // Reset the interrupted flag while still holding the mutex.
                node.m().interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                lock_guard.unlock();
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to wait_for(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
                lock_guard.lock();
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<Object, _, Handle<Object>>(interrupt_object, isolate);
                    break;
                }
            }
            if node.interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // We were woken via Wake.
                result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.sub(current_time);
                // DCHECK_GE(time_until_timeout.in_microseconds(), 0);
                node.cond.wait_for(get_wait_list().mutex(), time_until_timeout.p());
            } else {
                node.cond.wait(get_wait_list().mutex());
            }
            // Spurious wakeup, interrupt or timeout.
        }
        node.waiting.assign(false);
        wait_list.remove_node(node);
        result
    }

    pub unsafe fn wait_sync_impl_i32_futex_wait_list(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!node->IsWaiting());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            node.m().wait_location = *wait_location.deref_mut();
        }
        node.waiting.assign(true);
        wait_list.add_node(node);
        loop {
            if node.interrupted {
                // Reset the interrupted flag while still holding the mutex.
                node.m().interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                lock_guard.unlock();
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to wait_for(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
                lock_guard.lock();
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<Object, _, Handle<Object>>(interrupt_object, isolate);
                    break;
                }
            }
            if node.interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // We were woken via Wake.
                result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.sub(current_time);
                // DCHECK_GE(time_until_timeout.in_microseconds(), 0);
                node.cond.wait_for(get_wait_list().mutex(), time_until_timeout.p());
            } else {
                node.cond.wait(get_wait_list().mutex());
            }
            // Spurious wakeup, interrupt or timeout.
        }
        node.waiting.assign(false);
        wait_list.remove_node(node);
        result
    }

    pub unsafe fn wait_sync_impl_isize_futex_wait_list(
        isolate: Ptr<Isolate>,
        wait_list: Ptr<FutexWaitList>,
        node: Ptr<FutexWaitListNode>,
        lock_guard: Ptr<NoGarbageCollectionMutexGuard>,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        wait_location: optional_2<Ptr<rt::c_void>>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!node->IsWaiting());
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            node.m().wait_location = *wait_location.deref_mut();
        }
        node.waiting.assign(true);
        wait_list.add_node(node);
        loop {
            if node.interrupted {
                // Reset the interrupted flag while still holding the mutex.
                node.m().interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                lock_guard.unlock();
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to wait_for(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
                lock_guard.lock();
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<Object, _, Handle<Object>>(interrupt_object, isolate);
                    break;
                }
            }
            if node.interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // We were woken via Wake.
                result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.sub(current_time);
                // DCHECK_GE(time_until_timeout.in_microseconds(), 0);
                node.cond.wait_for(get_wait_list().mutex(), time_until_timeout.p());
            } else {
                node.cond.wait(get_wait_list().mutex());
            }
            // Spurious wakeup, interrupt or timeout.
        }
        node.waiting.assign(false);
        wait_list.remove_node(node);
        result
    }
}

rt::forward!(FutexEmulation as WaitSyncImplFutexManagedObjectWaitList<i32>: wait_sync_impl(isolate: Ptr<Isolate>, wait_list: Ptr<FutexManagedObjectWaitList>, node: Ptr<FutexWaitListNode>, lock_guard: Ptr<NoGarbageCollectionMutexGuard>, use_timeout: bool, timeout_time: TimeTicks, value: i32, loaded_value: i32, wait_location: optional_2<Ptr<rt::c_void>>) -> DirectHandle<Object, Handle<Object>> = Self::wait_sync_impl_i32_futex_managed_object_wait_list);
rt::forward!(FutexEmulation as WaitSyncImplFutexManagedObjectWaitList<isize>: wait_sync_impl(isolate: Ptr<Isolate>, wait_list: Ptr<FutexManagedObjectWaitList>, node: Ptr<FutexWaitListNode>, lock_guard: Ptr<NoGarbageCollectionMutexGuard>, use_timeout: bool, timeout_time: TimeTicks, value: isize, loaded_value: isize, wait_location: optional_2<Ptr<rt::c_void>>) -> DirectHandle<Object, Handle<Object>> = Self::wait_sync_impl_isize_futex_managed_object_wait_list);
rt::forward!(FutexEmulation as WaitSyncImpl<i32>: wait_sync_impl(isolate: Ptr<Isolate>, wait_list: Ptr<FutexWaitList>, node: Ptr<FutexWaitListNode>, lock_guard: Ptr<NoGarbageCollectionMutexGuard>, use_timeout: bool, timeout_time: TimeTicks, value: i32, loaded_value: i32, wait_location: optional_2<Ptr<rt::c_void>>) -> DirectHandle<Object, Handle<Object>> = Self::wait_sync_impl_i32_futex_wait_list);
rt::forward!(FutexEmulation as WaitSyncImpl<isize>: wait_sync_impl(isolate: Ptr<Isolate>, wait_list: Ptr<FutexWaitList>, node: Ptr<FutexWaitListNode>, lock_guard: Ptr<NoGarbageCollectionMutexGuard>, use_timeout: bool, timeout_time: TimeTicks, value: isize, loaded_value: isize, wait_location: optional_2<Ptr<rt::c_void>>) -> DirectHandle<Object, Handle<Object>> = Self::wait_sync_impl_isize_futex_wait_list);

pub unsafe fn get_weak_global<T: Copy>(ret: Ptr<Global<T>>, isolate: Ptr<Isolate>, object: Local<T>) {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    *ret.m() = Global::with_isolate(v8_isolate, object);
    let _global = rt::guard(ret);
    ret.set_weak();
    core::mem::forget(_global);
}

impl FutexWaitListNode {
    /// Create an async FutexWaitListNode.
    pub unsafe fn construct_with_backing_store(
        &self,
        mut backing_store: weak_ptr<BackingStore>,
        wait_location: Ptr<rt::c_void>,
        promise: DirectHandle<JSPromise>,
        isolate: Ptr<Isolate>,
    ) {
        let _backing_store = rt::guard(backing_store.p());
        self.cond.construct();
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
        self.m().wait_location = wait_location;
        self.m().waiting = AtomicBool::from_value(true);
        self.m().interrupted = false;
        self.m().in_sync_wait = false;
        self.m().async_state = {
            rt::scoped!(
                shared_ptr<TaskRunner>,
                t = V8::get_current_platform().get_foreground_task_runner(isolate.cast())
            );
            let backing_store_2 = backing_store.p();
            rt::object!(
                Global<Promise>,
                t_2 = get_weak_global::<Promise>(isolate, Utils::to_local_js_promise(promise))
            );
            rt::object!(
                Global<Context>,
                t_3 = get_weak_global::<Context>(
                    isolate,
                    Utils::to_local::<NativeContext, _, Context>(isolate.native_context())
                )
            );
            make_unique_with_args_async_state(isolate, t.p(), backing_store_2, t_2, t_3)
        };
    }
}

impl FutexEmulation {
    pub unsafe fn wait_async_i32(
        isolate: Ptr<Isolate>,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let factory = isolate.factory();
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability = <DirectHandle<JSPromise>>::from_handle(factory.new_js_promise(DirectHandle::new()));
        let mut result_kind = ResultKind::NotEqual;
        let wait_location = FutexWaitList::to_wait_location(array_buffer.deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        rt::scoped!(
            weak_ptr<BackingStore>,
            backing_store = weak_ptr::from_shared_ptr(rt::scoped(array_buffer.get_backing_store()).0)
        );
        let wait_list = get_wait_list();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location.cast::<atomic<i32, __atomic_base<i32>>>();
            let loaded_value = p.load(MEMORY_ORDER_SEQ_CST);
            if loaded_value != value {
                result_kind = ResultKind::NotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = ResultKind::TimedOut;
            } else {
                result_kind = ResultKind::Async;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()).cast::<FutexWaitListNode>();
                node.construct_with_backing_store(
                    weak_ptr::new_move(backing_store.p()),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    node.async_state.m().timeout_time = TimeTicks::now().add(rel_timeout);
                    rt::scoped!(unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>, task = make_unique_async_waiter_timeout_task(node.async_state.isolate_for_async_waiters.cancelable_task_manager(), node));
                    node.async_state.m().timeout_task_id = task.id();
                    node.async_state.task_runner.post_non_nestable_delayed_task(
                        unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_async_waiter_timeout_task(task.p()),
                        rel_timeout.in_seconds_f(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_622_VALUE.p() }),
                    );
                }
                wait_list.add_node(node);
            }
            // Leaving the block collapses the following steps:
            // 18.a. Perform LeaveCriticalSection(WL).
            // 19.b. Perform LeaveCriticalSection(WL).
            // 24. Perform LeaveCriticalSection(WL).
        }
        match result_kind {
            ResultKind::NotEqual => {
                // 18. If v is not equal to w, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "not-equal").
                //   e. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_handle_internalized_string(factory.not_equal_string()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::TimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_handle_internalized_string(factory.timed_out_string()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::Async => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
                let mut promises =
                    <DirectHandle<OrderedHashSet>>::with_object(native_context.atomics_waitasync_promises(), isolate);
                promises = OrderedHashSet::add_direct_handle(
                    isolate,
                    promises,
                    DirectHandle::from_direct_handle_js_promise(promise_capability),
                )
                .to_handle_checked();
                native_context.set_atomics_waitasync_promises(promises.deref());
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::from_handle_true(factory.true_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_direct_handle_js_promise(promise_capability), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
        }
        TaggedObject::from_tagged_impl(result.deref().base.base)
    }

    pub unsafe fn wait_async_isize(
        isolate: Ptr<Isolate>,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let factory = isolate.factory();
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability = <DirectHandle<JSPromise>>::from_handle(factory.new_js_promise(DirectHandle::new()));
        let mut result_kind = ResultKind::NotEqual;
        let wait_location = FutexWaitList::to_wait_location(array_buffer.deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        rt::scoped!(
            weak_ptr<BackingStore>,
            backing_store = weak_ptr::from_shared_ptr(rt::scoped(array_buffer.get_backing_store()).0)
        );
        let wait_list = get_wait_list();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location.cast::<atomic<isize, __atomic_base<isize>>>();
            let loaded_value = p.load(MEMORY_ORDER_SEQ_CST);
            if loaded_value != value {
                result_kind = ResultKind::NotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = ResultKind::TimedOut;
            } else {
                result_kind = ResultKind::Async;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()).cast::<FutexWaitListNode>();
                node.construct_with_backing_store(
                    weak_ptr::new_move(backing_store.p()),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    node.async_state.m().timeout_time = TimeTicks::now().add(rel_timeout);
                    rt::scoped!(unique_ptr<AsyncWaiterTimeoutTask, default_delete<AsyncWaiterTimeoutTask>>, task = make_unique_async_waiter_timeout_task(node.async_state.isolate_for_async_waiters.cancelable_task_manager(), node));
                    node.async_state.m().timeout_task_id = task.id();
                    node.async_state.task_runner.post_non_nestable_delayed_task(
                        unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_async_waiter_timeout_task(task.p()),
                        rel_timeout.in_seconds_f(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() }),
                    );
                }
                wait_list.add_node(node);
            }
            // Leaving the block collapses the following steps:
            // 18.a. Perform LeaveCriticalSection(WL).
            // 19.b. Perform LeaveCriticalSection(WL).
            // 24. Perform LeaveCriticalSection(WL).
        }
        match result_kind {
            ResultKind::NotEqual => {
                // 18. If v is not equal to w, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "not-equal").
                //   e. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_handle_internalized_string(factory.not_equal_string()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::TimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_handle_internalized_string(factory.timed_out_string()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::Async => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
                let mut promises =
                    <DirectHandle<OrderedHashSet>>::with_object(native_context.atomics_waitasync_promises(), isolate);
                promises = OrderedHashSet::add_direct_handle(
                    isolate,
                    promises,
                    DirectHandle::from_direct_handle_js_promise(promise_capability),
                )
                .to_handle_checked();
                native_context.set_atomics_waitasync_promises(promises.deref());
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.async_string()), DirectHandle::from_handle_true(factory.true_value()), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(result), DirectHandle::from_handle_internalized_string(factory.value_string()), DirectHandle::from_direct_handle_js_promise(promise_capability), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
        }
        TaggedObject::from_tagged_impl(result.deref().base.base)
    }
}

rt::forward!(FutexEmulation as WaitAsync<i32>: wait_async(isolate: Ptr<Isolate>, array_buffer: DirectHandle<JSArrayBuffer>, addr: usize, value: i32, use_timeout: bool, rel_timeout_ns: isize, call_type: FutexEmulationCallType) -> TaggedObject = Self::wait_async_i32);
rt::forward!(FutexEmulation as WaitAsync<isize>: wait_async(isolate: Ptr<Isolate>, array_buffer: DirectHandle<JSArrayBuffer>, addr: usize, value: isize, use_timeout: bool, rel_timeout_ns: isize, call_type: FutexEmulationCallType) -> TaggedObject = Self::wait_async_isize);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    NotEqual,
    TimedOut,
    Async,
}

impl FutexEmulation {
    pub unsafe fn wake_js_array_buffer(
        array_buffer: Tagged<JSArrayBuffer>,
        addr: usize,
        num_waiters_to_wake: u32,
    ) -> i32 {
        let wait_location = FutexWaitList::to_wait_location(array_buffer, addr);
        Self::wake(wait_location, num_waiters_to_wake)
    }

    /// Variant 2: Pass raw |addr| (used for WebAssembly atomic.notify).
    pub unsafe fn wake(wait_location: Ptr<rt::c_void>, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
        let location_lists = wait_list.location_lists.p();
        let it = location_lists.find(wait_location.p());
        if it.eq::<__tree_iterator<__value_type<Ptr<rt::c_void>, HeadAndTail>, Ptr<TreeNodeHeadAndTailVoid>>>(
            location_lists.end(),
        ) {
            return num_waiters_woken;
        }
        let mut node = it.arrow().second.head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                node = node.next;
                continue;
            }
            // Relying on wait_location here is not enough, since we need to guard
            // against the case where the BackingStore of the node has been deleted
            // during an async wait and a new BackingStore recreated in the same memory
            // area. Note that sync wait always keeps the backing store alive.
            // It is sufficient to check whether the node's backing store is expired
            // (and consider this a non-match). If it is not expired, it must be
            // identical to the backing store from which wait_location was computed by
            // the caller. In that case, the current context holds the arraybuffer and
            // backing store alive during this call, so it can not expire while we
            // execute this code.
            let matching_backing_store = !node.is_async() || !node.async_state.backing_store.expired();
            if matching_backing_store {
                node.waiting.assign(false);
                // Retrieve the next node to iterate before calling notify_async_waiter,
                // since notify_async_waiter will take the node out of the linked list.
                let next_node = node.next;
                if node.is_async() {
                    Self::notify_async_waiter(node);
                } else {
                    // wait_sync will remove the node from the list.
                    node.cond.notify_one();
                }
                node = next_node;
                if num_waiters_to_wake != Self::WAKE_ALL {
                    num_waiters_to_wake -= 1;
                }
                num_waiters_woken = num_waiters_woken.wrapping_add(1);
                continue;
            }
            // ---
            // Code below handles the unlikely case that this node's backing store was
            // deleted during an async wait and a new one was allocated in its place.
            // If there's no timeout, we clean up the node here. Otherwise, the timeout
            // task will eventually fire and clean it up.
            // ---
            rt::dcheck!(node.is_async());
            // Retrieve the next node to iterate before calling notify_async_waiter, since
            // notify_async_waiter takes the node out of this list and re-links it onto
            // another one, clobbering node->next.
            let next_node = node.next;
            if node.async_state.timeout_time.is_null() {
                // Backing store has been deleted and the node is still waiting, and
                // there's no timeout. It's never going to be woken up, so we can clean it
                // up now. We don't need to cancel the timeout task, because there is
                // none.

                // This cleanup code is not very efficient, since it only kicks in when
                // a new BackingStore has been created in the same memory area where the
                // deleted BackingStore was.
                rt::dcheck!(node.is_async());
                // DCHECK_EQ(CancelableTaskManager::INVALID_TASK_ID, node->async_state->timeout_task_id);
                node.async_state.m().waiting_for_main_thread_cleanup = true;
                node.waiting.assign(false);
                // This will schedule a task to call resolve_async_waiter_promises, which
                // will then delete the node.
                Self::notify_async_waiter(node);
            }
            node = next_node;
        }
        num_waiters_woken
    }

    /// Variant 3: Pass a waitqueue (used for WebAssembly waitqueue.notify).
    pub unsafe fn wake_usize(raw_waitqueue: usize, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let managed = cast::<Managed<FutexManagedObjectWaitList>, Object, _, Tagged<Managed<FutexManagedObjectWaitList>>>(
            TaggedObject::with_usize(raw_waitqueue),
        );
        rt::scoped!(ManagedPtr<FutexManagedObjectWaitList>, wait_list = managed.ptr());
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(get_wait_list().mutex()));
        let mut node = wait_list.arrow().head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            rt::dcheck!(!node.is_async());
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                node = node.next;
                continue;
            }
            node.waiting.assign(false);
            // WaitSyncImpl will remove the node from the list.
            node.cond.notify_one();
            node = node.next;
            if num_waiters_to_wake != Self::WAKE_ALL {
                num_waiters_to_wake -= 1;
            }
            num_waiters_woken = num_waiters_woken.wrapping_add(1);
        }
        num_waiters_woken
    }

    /// Remove the node's Promise from the NativeContext's Promise set.
    pub unsafe fn cleanup_async_waiter_promise(node: Ptr<FutexWaitListNode>) {
        rt::dcheck!(node.is_async());
        // This function must run in the main thread of node's Isolate. This function
        // may allocate memory. To avoid deadlocks, we shouldn't be holding the
        // FutexEmulationGlobalState::mutex.

        let isolate = node.async_state.isolate_for_async_waiters;
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        if !node.async_state.promise.is_empty() {
            let promise = cast::<JSPromise, JSPromise, _, DirectHandle<JSPromise>>(Utils::open_direct_handle_promise(
                node.async_state.promise.get(v8_isolate).deref(),
            ));
            // Promise keeps the NativeContext alive.
            // DCHECK(!node->async_state->native_context.is_empty());
            let native_context = cast::<NativeContext, NativeContext, _, DirectHandle<NativeContext>>(
                Utils::open_direct_handle_context(node.async_state.native_context.get(v8_isolate).deref()),
            );
            // Remove the Promise from the NativeContext's set.
            let mut promises =
                <DirectHandle<OrderedHashSet>>::with_object(native_context.atomics_waitasync_promises(), isolate);
            OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, promises.deref(), TaggedObject::from_tagged_impl(promise.deref().base.base));
            // DCHECK(was_deleted);
            promises = OrderedHashTable::<OrderedHashSet, 1>::shrink_direct_handle(isolate, promises);
            native_context.set_atomics_waitasync_promises(promises.deref());
        } else {
            // NativeContext keeps the Promise alive; if the Promise is dead then
            // surely NativeContext is too.
            // DCHECK(node->async_state->native_context.is_empty());
        }
    }

    pub unsafe fn resolve_async_waiter_promise(node: Ptr<FutexWaitListNode>) {
        rt::dcheck!(node.is_async());
        // This function must run in the main thread of node's Isolate.

        let isolate = node.async_state.isolate_for_async_waiters;
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        // Try to cancel the timeout task (if one exists). If the timeout task exists,
        // cancelling it will always succeed. It's not possible for the timeout task
        // to be running, since it's scheduled to run in the same thread as this task.

        // Using the CancelableTaskManager here is OK since the Isolate is guaranteed
        // to be alive - FutexEmulation::isolate_deinit removes all FutexWaitListNodes
        // owned by an Isolate which is going to die.
        node.cancel_timeout_task();
        // DCHECK(success);
        if node.async_state.waiting_for_main_thread_cleanup {
            // The node was determined to be unnecessary by Wake (e.g. because the
            // context died or backing store was deleted). Thus no further action is
            // necessary, we shouldn't resolve the promise.
            return;
        }
        if !node.async_state.promise.is_empty() {
            // DCHECK(!node->async_state->native_context.is_empty());
            let native_context = node.async_state.native_context.get(v8_isolate);
            rt::object!(context_scope = ContextScope::construct(native_context));
            let promise = <DirectHandle<JSPromise>>::from_handle(cast::<JSPromise, JSPromise, _, Handle_2<JSPromise>>(
                Utils::open_handle_promise(node.async_state.promise.get(v8_isolate).deref()),
            ));
            // When waiters are notified, their timeout_time is reset. Having a
            // non-zero timeout_time here means the waiter timed out.
            let result_string: DirectHandle<String> = if !node.async_state.timeout_time.eq(TimeTicks::new().base) {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().timed_out_string())
            } else {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().ok_string())
            };
            MaybeDirectHandle::from_maybe_handle(JSPromise::resolve(
                promise,
                DirectHandle::from_direct_handle(result_string),
            ));
            // DCHECK_IMPLIES(resolve_result.is_null(), isolate->is_execution_terminating());
        }
    }

    /// Resolve the Promises of the async waiters which belong to |isolate|.
    pub unsafe fn resolve_async_waiter_promises(isolate: Ptr<Isolate>) {
        // This function must run in the main thread of isolate.

        let wait_list = get_wait_list();
        let mut node: Ptr<FutexWaitListNode>;
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
            let isolate_map = wait_list.isolate_promises_to_resolve.p();
            let it = isolate_map.find(isolate.p());
            // DCHECK_NE(isolate_map.end(), it);
            node = it.arrow().second.head;
            isolate_map.erase(it.p());
        }
        // The list of nodes starting from "node" are no longer on any list, so it's
        // ok to iterate them without holding the mutex. We also need to not hold the
        // mutex while calling cleanup_async_waiter_promise, since it may allocate
        // memory.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        while !node.is_null() {
            rt::dcheck!(node.is_async());
            // DCHECK_EQ(isolate, node->async_state->isolate_for_async_waiters);
            // DCHECK(!node->waiting);
            if !isolate.is_execution_terminating() {
                Self::resolve_async_waiter_promise(node);
            }
            Self::cleanup_async_waiter_promise(node);
            // We've already tried to cancel the timeout task for the node; since we're
            // now in the same thread the timeout task is supposed to run, we know the
            // timeout task will never happen, and it's safe to delete the node here.
            // DCHECK_EQ(CancelableTaskManager::INVALID_TASK_ID, node->async_state->timeout_task_id);
            node = FutexWaitList::delete_async_waiter_node(node);
        }
    }

    pub unsafe fn handle_async_waiter_timeout(node: Ptr<FutexWaitListNode>) {
        // This function must run in the main thread of node's Isolate.
        rt::dcheck!(node.is_async());
        let wait_list = get_wait_list();
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
            node.async_state.m().timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                // If the Node is not waiting, it's already scheduled to have its Promise
                // resolved. Ignore the timeout.
                return;
            }
            wait_list.remove_node(node);
        }
        // "node" has been taken out of the lists, so it's ok to access it without
        // holding the mutex. We also need to not hold the mutex while calling
        // cleanup_async_waiter_promise, since it may allocate memory.
        let _handle_scope = rt::scoped(HandleScope::new(node.async_state.isolate_for_async_waiters));
        Self::resolve_async_waiter_promise(node);
        Self::cleanup_async_waiter_promise(node);
        if !node.is_null() {
            node.destroy();
            rt::operator_delete(node.cast::<rt::c_void>());
        }
    }

    /// Called before |isolate| dies. Removes async waiters owned by |isolate|.
    pub unsafe fn isolate_deinit(isolate: Ptr<Isolate>) {
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
        // Iterate all locations to find nodes belonging to "isolate" and delete them.
        // The Isolate is going away; don't bother cleaning up the Promises in the
        // NativeContext. Also we don't need to cancel the timeout tasks, since they
        // will be cancelled by Isolate::deinit.
        let location_lists = wait_list.location_lists.p();
        let mut it = location_lists.begin();
        while !it.eq::<__tree_iterator<__value_type<Ptr<rt::c_void>, HeadAndTail>, Ptr<TreeNodeHeadAndTailVoid>>>(
            location_lists.end(),
        ) {
            let head = it.arrow().second.head.p();
            let tail = it.arrow().second.tail.p();
            FutexWaitList::delete_nodes_for_isolate(isolate, head, tail);
            // head and tail are either both nullptr or both non-nullptr.
            rt::dcheck!((*head).is_null() == (*tail).is_null());
            if (*head).is_null() {
                it = location_lists.erase(it.p());
            } else {
                it.inc();
            }
        }
        let isolate_map = wait_list.isolate_promises_to_resolve.p();
        let mut it = isolate_map.find(isolate.p());
        if !it.eq::<__tree_iterator<__value_type<Ptr<Isolate>, HeadAndTail>, Ptr<TreeNodeHeadAndTailIsolate>>>(
            isolate_map.end(),
        ) {
            let mut node = it.arrow().second.head;
            while !node.is_null() {
                rt::dcheck!(node.is_async());
                // DCHECK_EQ(isolate, node->async_state->isolate_for_async_waiters);
                node.async_state.m().timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
                node = FutexWaitList::delete_async_waiter_node(node);
            }
            isolate_map.erase(it.p());
        }
        wait_list.verify();
    }

    /// Return the number of threads or async waiters waiting on |addr|. Should
    /// only be used for testing.
    pub unsafe fn num_waiters_for_testing(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> i32 {
        let wait_location = FutexWaitList::to_wait_location(array_buffer, addr);
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
        let mut num_waiters: i32 = 0;
        let location_lists = wait_list.location_lists.p();
        let it = location_lists.find(wait_location.p());
        if it.eq::<__tree_iterator<__value_type<Ptr<rt::c_void>, HeadAndTail>, Ptr<TreeNodeHeadAndTailVoid>>>(
            location_lists.end(),
        ) {
            return num_waiters;
        }
        let mut node = it.arrow().second.head;
        while !node.is_null() {
            'next: {
                if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                    break 'next;
                }
                if node.is_async() {
                    if node.async_state.backing_store.expired() {
                        break 'next;
                    }
                    // DCHECK_EQ(array_buffer->get_backing_store(), node->async_state->backing_store.lock());
                }
                num_waiters = num_waiters.wrapping_add(1);
            }
            node = node.next;
        }
        num_waiters
    }

    /// Return the number of async waiters which were waiting for |addr| and are
    /// now waiting for the Promises to be resolved. Should only be used for
    /// testing.
    pub unsafe fn num_unresolved_async_promises_for_testing(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> i32 {
        let wait_location = FutexWaitList::to_wait_location(array_buffer, addr);
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(wait_list.mutex()));
        let mut num_waiters: i32 = 0;
        let isolate_map = wait_list.isolate_promises_to_resolve.p();
        let begin = isolate_map.begin();
        let end = isolate_map.end();
        while !begin
            .eq::<__tree_iterator<__value_type<Ptr<Isolate>, HeadAndTail>, Ptr<TreeNodeHeadAndTailIsolate>>>(end)
        {
            let it = begin.deref();
            let mut node = it.second.head;
            while !node.is_null() {
                'next: {
                    rt::dcheck!(node.is_async());
                    if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&node.waiting) {
                        break 'next;
                    }
                    if wait_location != node.wait_location {
                        break 'next;
                    }
                    if node.async_state.backing_store.expired() {
                        break 'next;
                    }
                    // DCHECK_EQ(array_buffer->get_backing_store(), node->async_state->backing_store.lock());
                    num_waiters = num_waiters.wrapping_add(1);
                }
                node = node.next;
            }
            begin.inc();
        }
        num_waiters
    }
}

impl FutexWaitList {
    /// For checking the internal consistency of the FutexWaitList.
    pub unsafe fn verify(&self) {}

    /// Returns true if |node| is on the linked list starting with |head|.
    pub unsafe fn node_is_on_list(node: Ptr<FutexWaitListNode>, head: Ptr<FutexWaitListNode>) -> bool {
        let mut n = head;
        while !n.is_null() {
            if n == node {
                return true;
            }
            n = n.next;
        }
        false
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/futex_emulation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
