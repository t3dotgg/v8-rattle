// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_internal::WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just_move};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, TaskRunner, TaskVtable};
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseI32, AtomicBaseIsize, AtomicBaseTrue, AtomicI32, AtomicIsize, MEMORY_ORDER_SEQ_CST,
    __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::map::{LazySynthThreeWayComparatorHeadAndTailVoid, MapValueCompareHeadAndTailVoidLessVoid};
use crate::lib::memory::{
    UniquePtrAsyncState, UniquePtrAsyncWaiterTimeoutTask, UniquePtrResolveAsyncWaiterPromisesTask, UniquePtrTask,
    default_delete, eq_unique_ptr, make_unique_isolate, shared_ptr, weak_ptr,
};
use crate::lib::optional::optional;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_317_VALUE, SOURCE_LOCATION_IMPL_388_VALUE, SOURCE_LOCATION_IMPL_748_VALUE, source_location,
};
use crate::lib::utility::{make_pair, pair};
use crate::src::api::api::Utils;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Construct, Mutex};
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_map::{
    SmallMapHeadAndTailIsolate, SmallMapHeadAndTailVoid, SmallMapIteratorIsolate, SmallMapIteratorVoid,
};
use crate::src::baseline::baseline_batch_compiler;
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::memory::{make_unique_async_state, make_unique_async_waiter_timeout_task};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::execution::vm_state::VMState;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::contexts;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_exception_hole_object;
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, CancelableTaskManager, TryAbortResult};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitListNode {
    pub cond: ConditionVariable,
    /// prev and next are protected by `get_wait_list()::mutex()`.
    pub prev: *mut FutexWaitListNode,
    pub next: *mut FutexWaitListNode,
    /// The memory location the FutexWaitListNode is waiting on. Equals
    /// backing_store->buffer_start() + wait_addr at FutexWaitListNode creation
    /// time. This address is used find the node in the per-location list, or to
    /// remove it.
    /// Note that during an async wait the BackingStore might get deleted while
    /// this node is alive.
    pub wait_location: *mut rt::c_void,
    /// waiting is std::atomic<bool> to allow safe relaxed reads outside mutex
    /// locks.
    pub waiting: atomic<bool, AtomicBaseBool>,
    pub interrupted: bool,
    /// in_sync_wait tracks whether the isolate thread is executing inside a
    /// wait_sync scope. Modified exclusively by the isolate thread itself.
    pub in_sync_wait: bool,
    /// State used for an async wait; nullptr on sync waits.
    pub async_state: UniquePtrAsyncState,
}

impl FutexWaitListNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrAsyncState::destroy_2::<()>(&raw mut (*this).async_state);
        ConditionVariable::destroy(&raw mut (*this).cond);
    }
}

/// Async wait requires substantially more information than synchronous wait.
/// Hence store that additional information in a heap-allocated struct to make
/// it more obvious that this will only be needed for the async case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncState {
    pub isolate_for_async_waiters: *mut Isolate,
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
        this: *mut Self,
        isolate: *mut Isolate,
        mut task_runner: shared_ptr<TaskRunner>,
        mut backing_store: weak_ptr<BackingStore>,
        promise: *mut Global<Promise>,
        native_context: *mut Global<Context>,
    ) {
        let _task_runner = rt::guard(&raw mut task_runner);
        let _backing_store = rt::guard(&raw mut backing_store);
        (*this).isolate_for_async_waiters = isolate;
        (*this).task_runner = <shared_ptr<TaskRunner>>::new_move(&raw mut task_runner);
        (*this).backing_store = weak_ptr::<BackingStore>::new_move(&raw mut backing_store);
        Global::<Promise>::construct_move(&raw mut (*this).promise, promise);
        Global::<Context>::construct_move(&raw mut (*this).native_context, native_context);
        (*this).timeout_time = TimeTicks::new();
        (*this).timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
        (*this).waiting_for_main_thread_cleanup = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Assert that the timeout task was cancelled.
        Global::<Context>::destroy(&raw mut (*this).native_context);
        Global::<Promise>::destroy(&raw mut (*this).promise);
        weak_ptr::<BackingStore>::destroy(&raw mut (*this).backing_store);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
    }
}

impl FutexWaitListNode {
    /// Create a sync FutexWaitListNode.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConditionVariable::construct(&raw mut (*this).cond);
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        (*this).wait_location = std::ptr::null_mut::<rt::c_void>();
        (*this).waiting = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).interrupted = false;
        (*this).in_sync_wait = false;
        (*this).async_state = UniquePtrAsyncState::new();
    }

    #[inline]
    pub unsafe fn is_async(this: *const Self) -> bool {
        !eq_unique_ptr::<AsyncState, default_delete<AsyncState>>(
            (*this).async_state,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn is_in_sync_wait(this: *const Self) -> bool { (*this).in_sync_wait }

    #[inline]
    pub unsafe fn set_in_sync_wait(this: *mut Self, v: bool) { (*this).in_sync_wait = v; }
}

impl Destroy<(), (), (), 0, 0, 0> for AsyncState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AsyncState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexManagedObjectWaitList {
    pub head: *mut FutexWaitListNode,
    pub tail: *mut FutexWaitListNode,
}

impl FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { head: std::ptr::null_mut::<FutexWaitListNode>(), tail: std::ptr::null_mut::<FutexWaitListNode>() }
    }

    #[inline]
    pub unsafe fn add_node(this: *mut Self, node: *mut FutexWaitListNode) {
        if (*this).head.is_null() {
            (*this).tail = node;
            (*this).head = (*this).tail;
        } else {
            (*(*this).tail).next = node;
            (*node).prev = (*this).tail;
            (*node).next = std::ptr::null_mut::<FutexWaitListNode>();
            (*this).tail = node;
        }
    }

    #[inline]
    pub unsafe fn remove_node(this: *mut Self, node: *mut FutexWaitListNode) {
        if !(*node).prev.is_null() {
            (*(*node).prev).next = (*node).next;
        } else {
            (*this).head = (*node).next;
        }
        if !(*node).next.is_null() {
            (*(*node).next).prev = (*node).prev;
        } else {
            (*this).tail = (*node).prev;
        }
        (*node).next = std::ptr::null_mut::<FutexWaitListNode>();
        (*node).prev = std::ptr::null_mut::<FutexWaitListNode>();
    }
}

impl New for FutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn new() -> Self { FutexManagedObjectWaitList::new() }
}

impl AddNode for FutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: *mut FutexWaitListNode) {
        FutexManagedObjectWaitList::add_node(this, node)
    }
}

impl RemoveNode for FutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn remove_node(this: *mut Self, node: *mut FutexWaitListNode) {
        FutexManagedObjectWaitList::remove_node(this, node)
    }
}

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
    pub head: *mut FutexWaitListNode,
    pub tail: *mut FutexWaitListNode,
}

impl FutexWaitList {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        SmallMapHeadAndTailVoid::construct(&raw mut (*this).location_lists);
        (*this).isolate_promises_to_resolve = SmallMapHeadAndTailIsolate::new();
    }

    #[inline]
    pub unsafe fn to_wait_location(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> *mut rt::c_void {
        // Use the cheaper JSArrayBuffer::backing_store() accessor, but DCHECK that
        // it matches the start of the JSArrayBuffer::get_backing_store().
        (JSArrayBuffer::backing_store(array_buffer.arrow()) as *mut u8).add(addr) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn to_wait_location_backing_store(backing_store: *mut BackingStore, addr: usize) -> *mut rt::c_void {
        (BackingStore::buffer_start(backing_store) as *mut u8).add(addr) as *mut rt::c_void
    }

    /// Deletes "node" and returns the next node of its list.
    #[inline]
    pub unsafe fn delete_async_waiter_node(node: *mut FutexWaitListNode) -> *mut FutexWaitListNode {
        let next = (*node).next;
        if !(*node).prev.is_null() {
            (*(*node).prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = (*node).prev;
        }
        if !node.is_null() {
            FutexWaitListNode::destroy(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
        next
    }

    #[inline]
    pub unsafe fn delete_nodes_for_isolate(
        isolate: *mut Isolate,
        head: *mut *mut FutexWaitListNode,
        tail: *mut *mut FutexWaitListNode,
    ) {
        // For updating head & tail once we've iterated all nodes.
        let mut new_head: *mut FutexWaitListNode = std::ptr::null_mut::<FutexWaitListNode>();
        let mut new_tail: *mut FutexWaitListNode = std::ptr::null_mut::<FutexWaitListNode>();
        let mut node = *head;
        while !node.is_null() {
            if FutexWaitListNode::is_async(node) && (*(*node).async_state.arrow()).isolate_for_async_waiters == isolate
            {
                (*(*node).async_state.arrow()).timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
                node = Self::delete_async_waiter_node(node);
            } else {
                if new_head.is_null() {
                    new_head = node;
                }
                new_tail = node;
                node = (*node).next;
            }
        }
        *head = new_head;
        *tail = new_tail;
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex }
}

impl Construct for FutexWaitList {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { FutexWaitList::construct(this) }
}

pub unsafe fn get_wait_list() -> *mut FutexWaitList {
    // {get_wait_list} returns the lazily initialized global wait list.
    if GET_WAIT_LIST_OBJECT_GUARD.begin() {
        LeakyObject::<FutexWaitList>::construct(GET_WAIT_LIST_OBJECT.p());
        GET_WAIT_LIST_OBJECT_GUARD.end();
    }
    LeakyObject::<FutexWaitList>::get(GET_WAIT_LIST_OBJECT.p())
}

/// {get_wait_list} returns the lazily initialized global wait list.
pub static GET_WAIT_LIST_OBJECT: rt::Global<LeakyObject<FutexWaitList>> = rt::Global::zeroed();

pub static GET_WAIT_LIST_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl FutexWaitListNode {
    /// Returns false if the cancelling failed, true otherwise.
    pub unsafe fn cancel_timeout_task(this: *mut Self) -> bool {
        if (*(*this).async_state.arrow()).timeout_task_id == CancelableTaskManager::INVALID_TASK_ID {
            return true;
        }
        let cancelable_task_manager =
            Isolate::cancelable_task_manager((*(*this).async_state.arrow()).isolate_for_async_waiters);
        let return_value =
            CancelableTaskManager::try_abort(cancelable_task_manager, (*(*this).async_state.arrow()).timeout_task_id);
        (*(*this).async_state.arrow()).timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
        !matches!(return_value, TryAbortResult::TaskRunning)
    }

    pub unsafe fn notify_wake(this: *mut Self) {
        // Lock the global mutex before notifying. We know that the mutex
        // will have been unlocked if we are currently waiting on the condition
        // variable. The mutex will not be locked if FutexEmulation::wait hasn't
        // locked it yet. In that case, we set the interrupted
        // flag to true, which will be tested after the mutex locked by a future wait.
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(get_wait_list())));
        // Set the flag first so a woken thread will see it set.
        (*this).interrupted = true;
        // if not waiting, this will not have any effect.
        ConditionVariable::notify_one(&raw mut (*this).cond);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
}

impl ResolveAsyncWaiterPromisesTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr =
            &raw const RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr =
            &raw const RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) { FutexEmulation::resolve_async_waiter_promises((*this).isolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTaskVtable {
    pub destroy: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub delete: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub run: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub run_internal: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
}

pub static RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE: rt::Const<(
    rt::VTable<ResolveAsyncWaiterPromisesTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ResolveAsyncWaiterPromisesTaskVtable {
            destroy: ResolveAsyncWaiterPromisesTask::destroy,
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ResolveAsyncWaiterPromisesTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
                        as *mut ResolveAsyncWaiterPromisesTask,
                )
            },
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
                        as *mut ResolveAsyncWaiterPromisesTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl baseline_batch_compiler::Construct<Isolate> for ResolveAsyncWaiterPromisesTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        ResolveAsyncWaiterPromisesTask::construct(this, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTask {
    pub base: CancelableTask,
    pub node: *mut FutexWaitListNode,
}

impl AsyncWaiterTimeoutTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cancelable_task_manager: *mut CancelableTaskManager,
        node: *mut FutexWaitListNode,
    ) {
        CancelableTask::construct_from_cancelable_task_manager(this as *mut CancelableTask, cancelable_task_manager);
        (*this).base.base_cancelable.vptr = &raw const ASYNC_WAITER_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const ASYNC_WAITER_TIMEOUT_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).node = node;
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) { FutexEmulation::handle_async_waiter_timeout((*this).node); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub delete: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub run: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub run_internal: unsafe fn(*mut AsyncWaiterTimeoutTask),
}

pub static ASYNC_WAITER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncWaiterTimeoutTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncWaiterTimeoutTaskVtable {
            destroy: AsyncWaiterTimeoutTask::destroy,
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: AsyncWaiterTimeoutTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncWaiterTimeoutTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                AsyncWaiterTimeoutTask::destroy((p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
                    as *mut AsyncWaiterTimeoutTask)
            },
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
                        as *mut AsyncWaiterTimeoutTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl FutexEmulation {
    pub unsafe fn notify_async_waiter(node: *mut FutexWaitListNode) {
        // This function can run in any thread.

        let wait_list = get_wait_list();
        // Nullify the timeout time; this distinguishes timed out waiters from
        // woken up ones.
        (*(*node).async_state.arrow()).timeout_time = TimeTicks::new();
        FutexWaitList::remove_node(wait_list, node);
        // Schedule a task for resolving the Promise. It's still possible that the
        // timeout task runs before the promise resolving task. In that case, the
        // timeout task will just ignore the node.
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve;
        let it = SmallMapHeadAndTailIsolate::find(
            isolate_map,
            &raw const (*(*node).async_state.arrow()).isolate_for_async_waiters,
        );
        if SmallMapIteratorIsolate::eq(&raw const it, SmallMapHeadAndTailIsolate::end(isolate_map)) {
            // This Isolate doesn't have other Promises to resolve at the moment.
            SmallMapHeadAndTailIsolate::insert::<(), ()>(
                isolate_map,
                &pair::<*mut Isolate, HeadAndTail>::from_pair_move_4(&mut make_pair::<*mut Isolate, HeadAndTail>(
                    (*(*node).async_state.arrow()).isolate_for_async_waiters,
                    HeadAndTail { head: node, tail: node },
                )),
            );
            rt::scoped!(
                UniquePtrResolveAsyncWaiterPromisesTask,
                task = make_unique_isolate::<Isolate, ResolveAsyncWaiterPromisesTask>(
                    (*(*node).async_state.arrow()).isolate_for_async_waiters
                )
            );
            TaskRunner::post_non_nestable_task(
                (*(*node).async_state.arrow()).task_runner.arrow(),
                UniquePtrTask::from_unique_ptr_resolve_async_waiter_promises_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_317_VALUE.p() }),
            );
        } else {
            // Add this Node into the existing list.
            (*node).prev = (*SmallMapIteratorIsolate::arrow(&raw const it)).second.tail;
            (*(*SmallMapIteratorIsolate::arrow(&raw const it)).second.tail).next = node;
            (*SmallMapIteratorIsolate::arrow(&raw const it)).second.tail = node;
        }
    }
}

pub trait AddNode: Sized {
    unsafe fn add_node(this: *mut Self, node: *mut FutexWaitListNode);
}

impl FutexWaitList {
    pub unsafe fn add_node(this: *mut Self, node: *mut FutexWaitListNode) {
        let pair { first: it, second: inserted } = SmallMapHeadAndTailVoid::insert::<
            MapValueCompareHeadAndTailVoidLessVoid,
            LazySynthThreeWayComparatorHeadAndTailVoid,
        >(
            &raw mut (*this).location_lists,
            &pair::<*mut rt::c_void, HeadAndTail>::with_u1(
                (*node).wait_location,
                HeadAndTail { head: node, tail: node },
            ),
        );
        if !inserted {
            (*(*SmallMapIteratorVoid::arrow(&raw const it)).second.tail).next = node;
            (*node).prev = (*SmallMapIteratorVoid::arrow(&raw const it)).second.tail;
            (*SmallMapIteratorVoid::arrow(&raw const it)).second.tail = node;
        }
        Self::verify(this);
    }
}

impl AddNode for FutexWaitList {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: *mut FutexWaitListNode) { FutexWaitList::add_node(this, node) }
}

pub trait RemoveNode: Sized {
    unsafe fn remove_node(this: *mut Self, node: *mut FutexWaitListNode);
}

impl FutexWaitList {
    pub unsafe fn remove_node(this: *mut Self, node: *mut FutexWaitListNode) {
        if (*node).prev.is_null() && (*node).next.is_null() {
            // If the node was the last one on its list, delete the whole list.
            SmallMapHeadAndTailVoid::erase_void(&raw mut (*this).location_lists, &raw const (*node).wait_location);
        } else if !(*node).prev.is_null() && !(*node).next.is_null() {
            // If we have both a successor and a predecessor, skip the lookup in the
            // list and just update those two nodes directly.
            (*(*node).prev).next = (*node).next;
            (*(*node).next).prev = (*node).prev;
            (*node).next = std::ptr::null_mut::<FutexWaitListNode>();
            (*node).prev = std::ptr::null_mut::<FutexWaitListNode>();
        } else {
            // Otherwise we have to lookup in the list to find the head and tail
            // pointers.
            let it =
                SmallMapHeadAndTailVoid::find_void(&raw mut (*this).location_lists, &raw const (*node).wait_location);
            if !(*node).prev.is_null() {
                (*(*node).prev).next = std::ptr::null_mut::<FutexWaitListNode>();
                (*SmallMapIteratorVoid::arrow(&raw const it)).second.tail = (*node).prev;
                (*node).prev = std::ptr::null_mut::<FutexWaitListNode>();
            } else {
                (*SmallMapIteratorVoid::arrow(&raw const it)).second.head = (*node).next;
                (*(*node).next).prev = std::ptr::null_mut::<FutexWaitListNode>();
                (*node).next = std::ptr::null_mut::<FutexWaitListNode>();
            }
        }
        Self::verify(this);
    }
}

impl RemoveNode for FutexWaitList {
    #[inline(always)]
    unsafe fn remove_node(this: *mut Self, node: *mut FutexWaitListNode) { FutexWaitList::remove_node(this, node) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WaitReturnValue {
    Ok = 0,
    NotEqualValue = 1,
    TimedOut = 2,
}

pub unsafe fn wait_js_translate_return(isolate: *mut Isolate, res: TaggedObject) -> TaggedObject {
    if is_smi_object(res) {
        let val = Smi::to_int(res);
        match val {
            0 /* kOk */ => return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).ok_string().base.base.base),
            1 /* kNotEqualValue */ => return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).not_equal_string().base.base.base),
            2 /* kTimedOut */ => return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).timed_out_string().base.base.base),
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
        isolate: *mut Isolate,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        rel_timeout_ms: f64,
    ) -> TaggedObject {
        let res = Self::wait::<i32>(
            isolate,
            mode,
            array_buffer,
            addr,
            value,
            rel_timeout_ms,
            FutexEmulationCallType::IsNotWasm,
        );
        wait_js_translate_return(isolate, res)
    }

    /// An version of wait_js32 for int64_t values.
    pub unsafe fn wait_js64(
        isolate: *mut Isolate,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        rel_timeout_ms: f64,
    ) -> TaggedObject {
        let res = Self::wait::<isize>(
            isolate,
            mode,
            array_buffer,
            addr,
            value,
            rel_timeout_ms,
            FutexEmulationCallType::IsNotWasm,
        );
        wait_js_translate_return(isolate, res)
    }

    pub unsafe fn wait_wasm32(
        isolate: *mut Isolate,
        backing_store: *mut BackingStore,
        addr: usize,
        value: i32,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let wait_location = FutexWaitList::to_wait_location_backing_store(backing_store, addr);
        Self::wait_sync::<i32>(
            isolate,
            wait_location,
            value,
            rel_timeout_ns >= 0,
            rel_timeout_ns,
            FutexEmulationCallType::IsWasm,
        )
    }

    pub unsafe fn wait_wasm64(
        isolate: *mut Isolate,
        backing_store: *mut BackingStore,
        addr: usize,
        value: isize,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let wait_location = FutexWaitList::to_wait_location_backing_store(backing_store, addr);
        Self::wait_sync::<isize>(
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
    pub node: *mut FutexWaitListNode,
}

impl InSyncWaitScope {
    #[inline]
    pub unsafe fn new(node: *mut FutexWaitListNode) -> Self {
        let this = Self { node };
        FutexWaitListNode::set_in_sync_wait(this.node, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FutexWaitListNode::set_in_sync_wait((*this).node, false); }
}

impl rt::Destroy for InSyncWaitScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSyncWaitScope) { InSyncWaitScope::destroy(this) }
}

impl FutexEmulation {
    pub unsafe fn wait_wasm_managed_object<T: Copy>(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: T,
        rel_timeout_ns: isize,
    ) -> TaggedObject
    where
        Self: WaitSyncImpl<FutexManagedObjectWaitList, T>,
    {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::is_in_sync_wait(node) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::AtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.base.add(rel_timeout);
        }
        rt::scoped!(
            ManagedPtr<FutexManagedObjectWaitList>,
            wait_list = Managed::<FutexManagedObjectWaitList>::ptr::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(
                waitqueue.arrow()
            )
        );
        rt::scoped!(
            NoGarbageCollectionMutexGuard,
            lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(get_wait_list()))
        );
        let loaded_control_value = __atomic_base::<T, __cxx_atomic_base_impl<T>>::load(
            &raw const (*(HeapObject::address(object.arrow()).wrapping_add(offset as usize)
                as *mut atomic<T, AtomicBaseTrue<T>>))
                .base
                .base,
            MEMORY_ORDER_SEQ_CST,
        );
        <Self as WaitSyncImpl<FutexManagedObjectWaitList, T>>::wait_sync_impl(
            isolate,
            ManagedPtr::<FutexManagedObjectWaitList>::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional::<*mut rt::c_void>::new_4(),
        )
        .deref_object()
    }

    pub unsafe fn wait<T: Copy>(
        isolate: *mut Isolate,
        mode: WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: T,
        rel_timeout_ms: f64,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject
    where
        Self: WaitSyncImpl<FutexWaitList, T> + WaitAsync<T>,
    {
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
            return Self::wait_sync::<T>(
                isolate,
                FutexWaitList::to_wait_location(array_buffer.deref(), addr),
                value,
                use_timeout,
                rel_timeout_ns,
                call_type,
            );
        }
        <Self as WaitAsync<T>>::wait_async(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }

    pub unsafe fn wait_sync<T: Copy>(
        isolate: *mut Isolate,
        wait_location: *mut rt::c_void,
        value: T,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject
    where
        Self: WaitSyncImpl<FutexWaitList, T>,
    {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let wait_list = get_wait_list();
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::is_in_sync_wait(node) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::AtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.base.add(rel_timeout);
        }
        rt::scoped!(
            NoGarbageCollectionMutexGuard,
            lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list))
        );
        let p = wait_location as *mut atomic<T, AtomicBaseTrue<T>>;
        let loaded_value =
            __atomic_base::<T, __cxx_atomic_base_impl<T>>::load(&raw const (*p).base.base, MEMORY_ORDER_SEQ_CST);
        <Self as WaitSyncImpl<FutexWaitList, T>>::wait_sync_impl(
            isolate,
            wait_list,
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            optional::<*mut rt::c_void>::from_v_ref(wait_location),
        )
        .deref_object()
    }

    pub unsafe fn wait_sync_impl<WaitList: Copy>(
        isolate: *mut Isolate,
        wait_list: *mut WaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        mut wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object>
    where
        WaitList: AddNode + RemoveNode,
    {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location = *optional::<*mut rt::c_void>::deref_mut(&raw mut wait_location);
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, true);
        <WaitList as AddNode>::add_node(wait_list, node);
        loop {
            if (*node).interrupted {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                NoGarbageCollectionMutexGuard::unlock(lock_guard);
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
                let interrupt_object =
                    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
                NoGarbageCollectionMutexGuard::lock(lock_guard);
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<TaggedObject, Object>(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.base.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.base.sub(current_time);
                ConditionVariable::wait_for(
                    &raw mut (*node).cond,
                    FutexWaitList::mutex(get_wait_list()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::wait(&raw mut (*node).cond, FutexWaitList::mutex(get_wait_list()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
        <WaitList as RemoveNode>::remove_node(wait_list, node);
        result
    }

    pub unsafe fn wait_sync_impl_isize<WaitList: Copy>(
        isolate: *mut Isolate,
        wait_list: *mut WaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        mut wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object>
    where
        WaitList: AddNode + RemoveNode,
    {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location = *optional::<*mut rt::c_void>::deref_mut(&raw mut wait_location);
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, true);
        <WaitList as AddNode>::add_node(wait_list, node);
        loop {
            if (*node).interrupted {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                NoGarbageCollectionMutexGuard::unlock(lock_guard);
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
                let interrupt_object =
                    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
                NoGarbageCollectionMutexGuard::lock(lock_guard);
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<TaggedObject, Object>(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.base.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.base.sub(current_time);
                ConditionVariable::wait_for(
                    &raw mut (*node).cond,
                    FutexWaitList::mutex(get_wait_list()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::wait(&raw mut (*node).cond, FutexWaitList::mutex(get_wait_list()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
        <WaitList as RemoveNode>::remove_node(wait_list, node);
        result
    }
}

pub trait WaitWasmManagedObject<T>: Sized {
    unsafe fn wait_wasm_managed_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: T,
        rel_timeout_ns: isize,
    ) -> TaggedObject;
}

impl FutexEmulation {
    pub unsafe fn wait_wasm_managed_object_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: TaggedObject,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        let _state = rt::scoped(VMState::<{ StateTag::ATOMICS_WAIT as u16 }>::new(isolate));
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::is_in_sync_wait(node) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::AtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::now();
            timeout_time = current_time.base.add(rel_timeout);
        }
        rt::scoped!(
            ManagedPtr<FutexManagedObjectWaitList>,
            wait_list = Managed::<FutexManagedObjectWaitList>::ptr::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(
                waitqueue.arrow()
            )
        );
        rt::scoped!(
            NoGarbageCollectionMutexGuard,
            lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(get_wait_list()))
        );
        let loaded_control_value = <TaggedField<Object>>::seq_cst_load(object, offset);
        Self::wait_sync_impl_object(
            isolate,
            ManagedPtr::<FutexManagedObjectWaitList>::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional::<*mut rt::c_void>::new_4(),
        )
        .deref_object()
    }
}

impl WaitWasmManagedObject<i32> for FutexEmulation {
    #[inline(always)]
    unsafe fn wait_wasm_managed_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: i32,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        FutexEmulation::wait_wasm_managed_object::<i32>(
            isolate,
            object,
            offset,
            waitqueue,
            expected_value,
            rel_timeout_ns,
        )
    }
}

impl WaitWasmManagedObject<isize> for FutexEmulation {
    #[inline(always)]
    unsafe fn wait_wasm_managed_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: isize,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        FutexEmulation::wait_wasm_managed_object::<isize>(
            isolate,
            object,
            offset,
            waitqueue,
            expected_value,
            rel_timeout_ns,
        )
    }
}

impl WaitWasmManagedObject<TaggedObject> for FutexEmulation {
    #[inline(always)]
    unsafe fn wait_wasm_managed_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: TaggedObject,
        rel_timeout_ns: isize,
    ) -> TaggedObject {
        FutexEmulation::wait_wasm_managed_object_object(
            isolate,
            object,
            offset,
            waitqueue,
            expected_value,
            rel_timeout_ns,
        )
    }
}

pub trait WaitSyncImpl<WaitList, T>: Sized {
    unsafe fn wait_sync_impl(
        isolate: *mut Isolate,
        wait_list: *mut WaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: T,
        loaded_value: T,
        wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object>;
}

impl FutexEmulation {
    pub unsafe fn wait_sync_impl_object(
        isolate: *mut Isolate,
        wait_list: *mut FutexManagedObjectWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: TaggedObject,
        loaded_value: TaggedObject,
        mut wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value.base.ne(value.base) {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(WaitReturnValue::NotEqualValue as i32),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location = *optional::<*mut rt::c_void>::deref_mut(&raw mut wait_location);
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, true);
        FutexManagedObjectWaitList::add_node(wait_list, node);
        loop {
            if (*node).interrupted {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by handle_interrupts.
                NoGarbageCollectionMutexGuard::unlock(lock_guard);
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
                let interrupt_object =
                    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
                NoGarbageCollectionMutexGuard::lock(lock_guard);
                if is_exception_hole_object(interrupt_object) {
                    result = direct_handle_tagged::<TaggedObject, Object>(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(WaitReturnValue::Ok as i32),
                    isolate,
                ));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::now();
                if ge(current_time.base.cmp(timeout_time.base), CmpUnspecifiedParam { _empty: 0 }) {
                    result = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        Smi::from_int(WaitReturnValue::TimedOut as i32),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout = timeout_time.base.sub(current_time);
                ConditionVariable::wait_for(
                    &raw mut (*node).cond,
                    FutexWaitList::mutex(get_wait_list()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::wait(&raw mut (*node).cond, FutexWaitList::mutex(get_wait_list()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
        FutexManagedObjectWaitList::remove_node(wait_list, node);
        result
    }
}

impl<WaitList: Copy> WaitSyncImpl<WaitList, i32> for FutexEmulation
where
    WaitList: AddNode + RemoveNode,
{
    #[inline(always)]
    unsafe fn wait_sync_impl(
        isolate: *mut Isolate,
        wait_list: *mut WaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        FutexEmulation::wait_sync_impl::<WaitList>(
            isolate,
            wait_list,
            node,
            lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            wait_location,
        )
    }
}

impl<WaitList: Copy> WaitSyncImpl<WaitList, isize> for FutexEmulation
where
    WaitList: AddNode + RemoveNode,
{
    #[inline(always)]
    unsafe fn wait_sync_impl(
        isolate: *mut Isolate,
        wait_list: *mut WaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        wait_location: optional<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        FutexEmulation::wait_sync_impl_isize::<WaitList>(
            isolate,
            wait_list,
            node,
            lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            wait_location,
        )
    }
}

pub unsafe fn get_weak_global<T: Copy>(ret: *mut Global<T>, isolate: *mut Isolate, object: Local<T>) {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    *ret = Global::<T>::with_isolate(v8_isolate, object);
    let _global = rt::guard(ret);
    PersistentBase::<T>::set_weak(ret as *mut PersistentBase<T>);
    core::mem::forget(_global);
}

impl FutexWaitListNode {
    /// Create an async FutexWaitListNode.
    pub unsafe fn construct_with_backing_store(
        this: *mut Self,
        mut backing_store: weak_ptr<BackingStore>,
        wait_location: *mut rt::c_void,
        promise: DirectHandle<JSPromise>,
        isolate: *mut Isolate,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        ConditionVariable::construct(&raw mut (*this).cond);
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        (*this).wait_location = wait_location;
        (*this).waiting = atomic::<bool, AtomicBaseBool>::from_d(true);
        (*this).interrupted = false;
        (*this).in_sync_wait = false;
        (*this).async_state = {
            rt::temp!(t, shared_ptr<TaskRunner>);
            rt::temp!(t_2, Global<Promise>);
            rt::temp!(t_3, Global<Context>);
            *t.p() =
                Platform::get_foreground_task_runner(V8::get_current_platform(), isolate as *mut v8_isolate::Isolate);
            let a = t.live();
            get_weak_global::<Promise>(t_2.p(), isolate, Utils::to_local_js_promise(promise));
            let a_2 = t_2.live();
            get_weak_global::<Context>(
                t_3.p(),
                isolate,
                Utils::to_local::<NativeContext, Context>(Isolate::native_context(isolate)),
            );
            let a_3 = t_3.live();
            make_unique_async_state(isolate, a, &raw mut backing_store, a_2, a_3)
        };
    }
}

pub trait WaitAsync<T>: Sized {
    unsafe fn wait_async(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: T,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject;
}

impl FutexEmulation {
    pub unsafe fn wait_async_i32(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability =
            DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(factory, DirectHandle::<Object>::new()));
        let mut result_kind = ResultKind::NotEqual;
        let wait_location = FutexWaitList::to_wait_location(array_buffer.deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        rt::scoped!(
            weak_ptr<BackingStore>,
            backing_store = weak_ptr::<BackingStore>::from_shared_ptr(
                rt::scoped(JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())).0
            )
        );
        let wait_list = get_wait_list();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut AtomicI32;
            let loaded_value = AtomicBaseI32::load(&raw const (*p).base.base, MEMORY_ORDER_SEQ_CST);
            if loaded_value != value {
                result_kind = ResultKind::NotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = ResultKind::TimedOut;
            } else {
                result_kind = ResultKind::Async;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::construct_with_backing_store(
                    node,
                    weak_ptr::<BackingStore>::new_move(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state.arrow()).timeout_time = TimeTicks::now().base.add(rel_timeout);
                    rt::scoped!(
                        UniquePtrAsyncWaiterTimeoutTask,
                        task = make_unique_async_waiter_timeout_task(
                            Isolate::cancelable_task_manager((*(*node).async_state.arrow()).isolate_for_async_waiters),
                            node
                        )
                    );
                    (*(*node).async_state.arrow()).timeout_task_id =
                        Cancelable::id(&raw mut (*task.arrow()).base.base_cancelable);
                    TaskRunner::post_non_nestable_delayed_task(
                        (*(*node).async_state.arrow()).task_runner.arrow(),
                        UniquePtrTask::from_unique_ptr_async_waiter_timeout_task(&raw mut task),
                        TimeDelta::in_seconds_f(&raw const rel_timeout),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_748_VALUE.p() }),
                    );
                }
                FutexWaitList::add_node(wait_list, node);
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
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::not_equal_string::<Isolate>(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::TimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::timed_out_string::<Isolate>(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::Async => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
                let mut promises = DirectHandle::<OrderedHashSet>::with_object(
                    contexts::Context::atomics_waitasync_promises(
                        native_context.arrow().arrow().arrow() as *const contexts::Context
                    ),
                    isolate,
                );
                promises = OrderedHashSet::add_direct_handle(
                    isolate,
                    promises,
                    DirectHandle::<Object>::from_direct_handle_js_promise(promise_capability),
                )
                .to_handle_checked();
                contexts::Context::set_atomics_waitasync_promises(
                    native_context.arrow().arrow().arrow() as *mut contexts::Context,
                    promises.deref(),
                );
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle_js_promise(promise_capability), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
        }
        TaggedObject::from_tagged_impl(result.deref().base.base)
    }

    pub unsafe fn wait_async_isize(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        let rel_timeout = TimeDelta::from_nanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability =
            DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(factory, DirectHandle::<Object>::new()));
        let mut result_kind = ResultKind::NotEqual;
        let wait_location = FutexWaitList::to_wait_location(array_buffer.deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        rt::scoped!(
            weak_ptr<BackingStore>,
            backing_store = weak_ptr::<BackingStore>::from_shared_ptr(
                rt::scoped(JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())).0
            )
        );
        let wait_list = get_wait_list();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut AtomicIsize;
            let loaded_value = AtomicBaseIsize::load(&raw const (*p).base.base, MEMORY_ORDER_SEQ_CST);
            if loaded_value != value {
                result_kind = ResultKind::NotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = ResultKind::TimedOut;
            } else {
                result_kind = ResultKind::Async;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::construct_with_backing_store(
                    node,
                    weak_ptr::<BackingStore>::new_move(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state.arrow()).timeout_time = TimeTicks::now().base.add(rel_timeout);
                    rt::scoped!(
                        UniquePtrAsyncWaiterTimeoutTask,
                        task = make_unique_async_waiter_timeout_task(
                            Isolate::cancelable_task_manager((*(*node).async_state.arrow()).isolate_for_async_waiters),
                            node
                        )
                    );
                    (*(*node).async_state.arrow()).timeout_task_id =
                        Cancelable::id(&raw mut (*task.arrow()).base.base_cancelable);
                    TaskRunner::post_non_nestable_delayed_task(
                        (*(*node).async_state.arrow()).task_runner.arrow(),
                        UniquePtrTask::from_unique_ptr_async_waiter_timeout_task(&raw mut task),
                        TimeDelta::in_seconds_f(&raw const rel_timeout),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() }),
                    );
                }
                FutexWaitList::add_node(wait_list, node);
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
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::not_equal_string::<Isolate>(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::TimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::timed_out_string::<Isolate>(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            ResultKind::Async => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
                let mut promises = DirectHandle::<OrderedHashSet>::with_object(
                    contexts::Context::atomics_waitasync_promises(
                        native_context.arrow().arrow().arrow() as *const contexts::Context
                    ),
                    isolate,
                );
                promises = OrderedHashSet::add_direct_handle(
                    isolate,
                    promises,
                    DirectHandle::<Object>::from_direct_handle_js_promise(promise_capability),
                )
                .to_handle_checked();
                contexts::Context::set_atomics_waitasync_promises(
                    native_context.arrow().arrow().arrow() as *mut contexts::Context,
                    promises.deref(),
                );
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::async_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(result), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle_js_promise(promise_capability), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
        }
        TaggedObject::from_tagged_impl(result.deref().base.base)
    }
}

impl WaitAsync<i32> for FutexEmulation {
    #[inline(always)]
    unsafe fn wait_async(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        FutexEmulation::wait_async_i32(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }
}

impl WaitAsync<isize> for FutexEmulation {
    #[inline(always)]
    unsafe fn wait_async(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulationCallType,
    ) -> TaggedObject {
        FutexEmulation::wait_async_isize(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }
}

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
    pub unsafe fn wake(wait_location: *mut rt::c_void, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let location_lists = &raw mut (*wait_list).location_lists;
        let it = SmallMapHeadAndTailVoid::find_void(location_lists, &raw const wait_location);
        if SmallMapIteratorVoid::eq(&raw const it, SmallMapHeadAndTailVoid::end(location_lists)) {
            return num_waiters_woken;
        }
        let mut node = (*SmallMapIteratorVoid::arrow(&raw const it)).second.head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                node = (*node).next;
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
            let matching_backing_store =
                !FutexWaitListNode::is_async(node) || !(*(*node).async_state.arrow()).backing_store.expired();
            if matching_backing_store {
                atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
                // Retrieve the next node to iterate before calling notify_async_waiter,
                // since notify_async_waiter will take the node out of the linked list.
                let next_node = (*node).next;
                if FutexWaitListNode::is_async(node) {
                    Self::notify_async_waiter(node);
                } else {
                    // wait_sync will remove the node from the list.
                    ConditionVariable::notify_one(&raw mut (*node).cond);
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
            // Retrieve the next node to iterate before calling notify_async_waiter, since
            // notify_async_waiter takes the node out of this list and re-links it onto
            // another one, clobbering node->next.
            let next_node = (*node).next;
            if (*(*node).async_state.arrow()).timeout_time.base.is_null() {
                // Backing store has been deleted and the node is still waiting, and
                // there's no timeout. It's never going to be woken up, so we can clean it
                // up now. We don't need to cancel the timeout task, because there is
                // none.

                // This cleanup code is not very efficient, since it only kicks in when
                // a new BackingStore has been created in the same memory area where the
                // deleted BackingStore was.
                (*(*node).async_state.arrow()).waiting_for_main_thread_cleanup = true;
                atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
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
        let managed = cast::<
            TaggedObject,
            Tagged<Managed<FutexManagedObjectWaitList>>,
            Managed<FutexManagedObjectWaitList>,
            Object,
        >(TaggedObject::with_o(raw_waitqueue));
        rt::scoped!(
            ManagedPtr<FutexManagedObjectWaitList>,
            wait_list = Managed::<FutexManagedObjectWaitList>::ptr::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(
                managed.arrow()
            )
        );
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(get_wait_list())));
        let mut node = (*ManagedPtr::<FutexManagedObjectWaitList>::arrow(&raw mut wait_list)).head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                node = (*node).next;
                continue;
            }
            atomic::<bool, AtomicBaseBool>::assign(&raw mut (*node).waiting, false);
            // WaitSyncImpl will remove the node from the list.
            ConditionVariable::notify_one(&raw mut (*node).cond);
            node = (*node).next;
            if num_waiters_to_wake != Self::WAKE_ALL {
                num_waiters_to_wake -= 1;
            }
            num_waiters_woken = num_waiters_woken.wrapping_add(1);
        }
        num_waiters_woken
    }

    /// Remove the node's Promise from the NativeContext's Promise set.
    pub unsafe fn cleanup_async_waiter_promise(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate. This function
        // may allocate memory. To avoid deadlocks, we shouldn't be holding the
        // FutexEmulationGlobalState::mutex.

        let isolate = (*(*node).async_state.arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        if !(*(*node).async_state.arrow()).promise.base.base.is_empty() {
            let promise = cast::<DirectHandle<JSPromise>, DirectHandle<JSPromise>, JSPromise, JSPromise>(
                Utils::open_direct_handle_promise(Local::<Promise>::deref(&PersistentBase::<Promise>::get(
                    &raw const (*(*node).async_state.arrow()).promise.base,
                    v8_isolate,
                ))),
            );
            // Promise keeps the NativeContext alive.
            let native_context =
                cast::<DirectHandle<NativeContext>, DirectHandle<NativeContext>, NativeContext, NativeContext>(
                    Utils::open_direct_handle_context(Local::<Context>::deref(&PersistentBase::<Context>::get(
                        &raw const (*(*node).async_state.arrow()).native_context.base,
                        v8_isolate,
                    ))),
                );
            // Remove the Promise from the NativeContext's set.
            let mut promises = DirectHandle::<OrderedHashSet>::with_object(
                contexts::Context::atomics_waitasync_promises(
                    native_context.arrow().arrow().arrow() as *const contexts::Context
                ),
                isolate,
            );
            OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                promises.deref(),
                TaggedObject::from_tagged_impl(promise.deref().base.base),
            );
            promises = OrderedHashTable::<OrderedHashSet, 1>::shrink_direct_handle(isolate, promises);
            contexts::Context::set_atomics_waitasync_promises(
                native_context.arrow().arrow().arrow() as *mut contexts::Context,
                promises.deref(),
            );
        } else {
            // NativeContext keeps the Promise alive; if the Promise is dead then
            // surely NativeContext is too.
        }
    }

    pub unsafe fn resolve_async_waiter_promise(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate.

        let isolate = (*(*node).async_state.arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        // Try to cancel the timeout task (if one exists). If the timeout task exists,
        // cancelling it will always succeed. It's not possible for the timeout task
        // to be running, since it's scheduled to run in the same thread as this task.

        // Using the CancelableTaskManager here is OK since the Isolate is guaranteed
        // to be alive - FutexEmulation::isolate_deinit removes all FutexWaitListNodes
        // owned by an Isolate which is going to die.
        FutexWaitListNode::cancel_timeout_task(node);
        if (*(*node).async_state.arrow()).waiting_for_main_thread_cleanup {
            // The node was determined to be unnecessary by Wake (e.g. because the
            // context died or backing store was deleted). Thus no further action is
            // necessary, we shouldn't resolve the promise.
            return;
        }
        if !(*(*node).async_state.arrow()).promise.base.base.is_empty() {
            let native_context = PersistentBase::<Context>::get(
                &raw const (*(*node).async_state.arrow()).native_context.base,
                v8_isolate,
            );
            rt::object!(context_scope = ContextScope::construct(native_context));
            let promise = DirectHandle::<JSPromise>::from_handle(cast::<
                Handle<JSPromise>,
                Handle<JSPromise>,
                JSPromise,
                JSPromise,
            >(Utils::open_handle_promise(Local::<
                Promise,
            >::deref(
                &PersistentBase::<Promise>::get(&raw const (*(*node).async_state.arrow()).promise.base, v8_isolate),
            ))));
            // When waiters are notified, their timeout_time is reset. Having a
            // non-zero timeout_time here means the waiter timed out.
            let result_string: DirectHandle<String> = if !(*(*node).async_state.arrow())
                .timeout_time
                .base
                .eq(TimeTicks::new().base)
            {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::timed_out_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            } else {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::ok_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            };
            MaybeDirectHandle::<Object>::from_maybe_handle(JSPromise::resolve(
                promise,
                DirectHandle::<Object>::from_direct_handle(result_string),
            ));
        }
    }

    /// Resolve the Promises of the async waiters which belong to |isolate|.
    pub unsafe fn resolve_async_waiter_promises(isolate: *mut Isolate) {
        // This function must run in the main thread of isolate.

        let wait_list = get_wait_list();
        let mut node: *mut FutexWaitListNode;
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve;
            let it = SmallMapHeadAndTailIsolate::find(isolate_map, &raw const isolate);
            node = (*SmallMapIteratorIsolate::arrow(&raw const it)).second.head;
            SmallMapHeadAndTailIsolate::erase(isolate_map, &raw const it);
        }
        // The list of nodes starting from "node" are no longer on any list, so it's
        // ok to iterate them without holding the mutex. We also need to not hold the
        // mutex while calling cleanup_async_waiter_promise, since it may allocate
        // memory.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        while !node.is_null() {
            if !Isolate::is_execution_terminating(isolate) {
                Self::resolve_async_waiter_promise(node);
            }
            Self::cleanup_async_waiter_promise(node);
            // We've already tried to cancel the timeout task for the node; since we're
            // now in the same thread the timeout task is supposed to run, we know the
            // timeout task will never happen, and it's safe to delete the node here.
            node = FutexWaitList::delete_async_waiter_node(node);
        }
    }

    pub unsafe fn handle_async_waiter_timeout(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate.
        let wait_list = get_wait_list();
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            (*(*node).async_state.arrow()).timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
            if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                // If the Node is not waiting, it's already scheduled to have its Promise
                // resolved. Ignore the timeout.
                return;
            }
            FutexWaitList::remove_node(wait_list, node);
        }
        // "node" has been taken out of the lists, so it's ok to access it without
        // holding the mutex. We also need to not hold the mutex while calling
        // cleanup_async_waiter_promise, since it may allocate memory.
        let _handle_scope = rt::scoped(HandleScope::new((*(*node).async_state.arrow()).isolate_for_async_waiters));
        Self::resolve_async_waiter_promise(node);
        Self::cleanup_async_waiter_promise(node);
        if !node.is_null() {
            FutexWaitListNode::destroy(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
    }

    /// Called before |isolate| dies. Removes async waiters owned by |isolate|.
    pub unsafe fn isolate_deinit(isolate: *mut Isolate) {
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        // Iterate all locations to find nodes belonging to "isolate" and delete them.
        // The Isolate is going away; don't bother cleaning up the Promises in the
        // NativeContext. Also we don't need to cancel the timeout tasks, since they
        // will be cancelled by Isolate::deinit.
        let location_lists = &raw mut (*wait_list).location_lists;
        let mut it = SmallMapHeadAndTailVoid::begin(location_lists);
        while !SmallMapIteratorVoid::eq(&raw const it, SmallMapHeadAndTailVoid::end(location_lists)) {
            let head = &raw mut (*SmallMapIteratorVoid::arrow(&raw const it)).second.head;
            let tail = &raw mut (*SmallMapIteratorVoid::arrow(&raw const it)).second.tail;
            FutexWaitList::delete_nodes_for_isolate(isolate, head, tail);
            // head and tail are either both nullptr or both non-nullptr.
            if (*head).is_null() {
                it = SmallMapHeadAndTailVoid::erase(location_lists, &raw const it);
            } else {
                SmallMapIteratorVoid::inc(&raw mut it);
            }
        }
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve;
        let mut it = SmallMapHeadAndTailIsolate::find(isolate_map, &raw const isolate);
        if !SmallMapIteratorIsolate::eq(&raw const it, SmallMapHeadAndTailIsolate::end(isolate_map)) {
            let mut node = (*SmallMapIteratorIsolate::arrow(&raw const it)).second.head;
            while !node.is_null() {
                (*(*node).async_state.arrow()).timeout_task_id = CancelableTaskManager::INVALID_TASK_ID;
                node = FutexWaitList::delete_async_waiter_node(node);
            }
            SmallMapHeadAndTailIsolate::erase(isolate_map, &raw const it);
        }
        FutexWaitList::verify(wait_list);
    }

    /// Return the number of threads or async waiters waiting on |addr|. Should
    /// only be used for testing.
    pub unsafe fn num_waiters_for_testing(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> i32 {
        let wait_location = FutexWaitList::to_wait_location(array_buffer, addr);
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let location_lists = &raw mut (*wait_list).location_lists;
        let it = SmallMapHeadAndTailVoid::find_void(location_lists, &raw const wait_location);
        if SmallMapIteratorVoid::eq(&raw const it, SmallMapHeadAndTailVoid::end(location_lists)) {
            return num_waiters;
        }
        let mut node = (*SmallMapIteratorVoid::arrow(&raw const it)).second.head;
        while !node.is_null() {
            'next: {
                if !AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                    break 'next;
                }
                if FutexWaitListNode::is_async(node) {
                    if (*(*node).async_state.arrow()).backing_store.expired() {
                        break 'next;
                    }
                }
                num_waiters = num_waiters.wrapping_add(1);
            }
            node = (*node).next;
        }
        num_waiters
    }

    /// Return the number of async waiters which were waiting for |addr| and are
    /// now waiting for the Promises to be resolved. Should only be used for
    /// testing.
    pub unsafe fn num_unresolved_async_promises_for_testing(array_buffer: Tagged<JSArrayBuffer>, addr: usize) -> i32 {
        let wait_location = FutexWaitList::to_wait_location(array_buffer, addr);
        let wait_list = get_wait_list();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve;
        let mut begin = SmallMapHeadAndTailIsolate::begin(isolate_map);
        let end = SmallMapHeadAndTailIsolate::end(isolate_map);
        while !SmallMapIteratorIsolate::eq(&raw const begin, end) {
            let it = SmallMapIteratorIsolate::deref(&raw const begin) as *const pair<*mut Isolate, HeadAndTail>;
            let mut node = (*it).second.head;
            while !node.is_null() {
                'next: {
                    if AtomicBaseBool::to_bool(&raw const (*node).waiting.base) {
                        break 'next;
                    }
                    if wait_location != (*node).wait_location {
                        break 'next;
                    }
                    if (*(*node).async_state.arrow()).backing_store.expired() {
                        break 'next;
                    }
                    num_waiters = num_waiters.wrapping_add(1);
                }
                node = (*node).next;
            }
            SmallMapIteratorIsolate::inc(&raw mut begin);
        }
        num_waiters
    }
}

impl FutexWaitList {
    /// For checking the internal consistency of the FutexWaitList.
    pub unsafe fn verify(this: *const Self) {}

    /// Returns true if |node| is on the linked list starting with |head|.
    pub unsafe fn node_is_on_list(node: *mut FutexWaitListNode, head: *mut FutexWaitListNode) -> bool {
        let mut n = head;
        while !n.is_null() {
            if n == node {
                return true;
            }
            n = (*n).next;
        }
        false
    }
}
