// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h

use crate::include::v8_context::Context_Scope;
use crate::include::v8_local_handle::{Local_Context, Local_Promise};
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool};
use crate::include::v8_persistent_handle::{Global_Context, Global_Promise, PersistentBase_Context, PersistentBase_Promise};
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_isize_0, atomic_bool, atomic_i32, atomic_isize,
};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::lib::__memory::shared_ptr::{shared_ptr_TaskRunner, weak_ptr_BackingStore};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_05b6f, __Cr_source_location___impl_value_2a6d7,
    __Cr_source_location___impl_value_a912e, source_location,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_map::{SmallMap_7063, SmallMap_7063_iterator, SmallMap_e939, SmallMap_e939_iterator};
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::LeakyObject_FutexWaitList;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_AsyncState_094c, make_unique_ddfc, make_unique_e64c, op_eq_AsyncState_4e35,
    unique_ptr_AsyncState,
};
use crate::src::copies::lib::__optional::optional::optional_void_ptr;
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_f7034,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_82512, make_pair_Isolate_ptr_ref_HeadAndTail,
    pair_const_Isolate_ptr_HeadAndTail, pair_const_void_ptr_HeadAndTail,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::execution::vm_state::VMState_7;
use crate::src::handles::handles::{
    DirectHandle_JSArrayBuffer, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPromise,
    DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_OrderedHashSet, DirectHandle_String_, HandleScope, direct_handle_Object, direct_handle_Smi,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::V8;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    Cast_63ea, Cast_JSPromise_JSPromise_DirectHandle, Cast_JSPromise_JSPromise_Handle, Cast_NativeContext_9eda,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::managed::{Managed_FutexManagedObjectWaitList, Managed_FutexManagedObjectWaitList_Ptr};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable_OrderedHashSet_1};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_9b98, Tagged_HeapObject, Tagged_JSArrayBuffer, Tagged_Object};
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, CancelableTaskManager, try_abort_result};

// A {FutexWaitList} manages all contexts waiting (synchronously or
// asynchronously) on any address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitList {
    // `mutex` protects the composition of the fields below (i.e. no elements may
    // be added or removed without holding this mutex), as well as the `waiting_`
    // and `interrupted_` fields for each individual list node that is currently
    // part of the list. It must be the mutex used together with the `cond_`
    // condition variable of such nodes.
    pub mutex_: Mutex,
    // Location inside a shared buffer -> linked list of Nodes waiting on that
    // location.
    // As long as the map does not grow beyond 16 entries, there is no dynamic
    // allocation and deallocation happening in wait or wake, which reduces the
    // time spend in the critical section.
    pub location_lists_: SmallMap_e939,
    // Isolate* -> linked list of Nodes which are waiting for their Promises to
    // be resolved.
    pub isolate_promises_to_resolve_: SmallMap_7063,
}

impl FutexWaitList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        SmallMap_e939::ctor(&raw mut (*this).location_lists_);
        (*this).isolate_promises_to_resolve_ = SmallMap_7063::new();
    }

    #[inline]
    pub unsafe fn ToWaitLocation_Tagged_JSArrayBuffer(
        array_buffer: Tagged_JSArrayBuffer,
        addr: usize,
    ) -> *mut rt::c_void {
        (JSArrayBuffer::backing_store(array_buffer.op_arrow()) as *mut u8).add(addr) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn ToWaitLocation(backing_store: *mut BackingStore, addr: usize) -> *mut rt::c_void {
        (BackingStore::buffer_start(backing_store) as *mut u8).add(addr) as *mut rt::c_void
    }

    // Deletes "node" and returns the next node of its list.
    #[inline]
    pub unsafe fn DeleteAsyncWaiterNode(node: *mut FutexWaitListNode) -> *mut FutexWaitListNode {
        let next = (*node).next_;
        if !(*node).prev_.is_null() {
            (*(*node).prev_).next_ = next;
        }
        if !next.is_null() {
            (*next).prev_ = (*node).prev_;
        }
        if !node.is_null() {
            FutexWaitListNode::dtor(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
        next
    }

    #[inline]
    pub unsafe fn DeleteNodesForIsolate(
        isolate: *mut Isolate,
        head: *mut *mut FutexWaitListNode,
        tail: *mut *mut FutexWaitListNode,
    ) {
        // For updating head & tail once we've iterated all nodes.
        let mut new_head: *mut FutexWaitListNode = std::ptr::null_mut::<FutexWaitListNode>();
        let mut new_tail: *mut FutexWaitListNode = std::ptr::null_mut::<FutexWaitListNode>();
        let mut node = *head;
        while !node.is_null() {
            if FutexWaitListNode::IsAsync(node)
                && (*(*node).async_state_.op_arrow()).isolate_for_async_waiters == isolate
            {
                (*(*node).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
                node = Self::DeleteAsyncWaiterNode(node);
            } else {
                if new_head.is_null() {
                    new_head = node;
                }
                new_tail = node;
                node = (*node).next_;
            }
        }
        *head = new_head;
        *tail = new_tail;
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitList_HeadAndTail {
    pub head: *mut FutexWaitListNode,
    pub tail: *mut FutexWaitListNode,
}

pub static GetWaitList_object: rt::Global<LeakyObject_FutexWaitList> = rt::Global::zeroed();

pub static GetWaitList_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetWaitList() -> *mut FutexWaitList {
    if GetWaitList_object_guard.begin() {
        LeakyObject_FutexWaitList::ctor(GetWaitList_object.p());
        GetWaitList_object_guard.end();
    }
    LeakyObject_FutexWaitList::get(GetWaitList_object.p())
}

impl FutexWaitListNode {
    pub unsafe fn CancelTimeoutTask(this: *mut Self) -> bool {
        if (*(*this).async_state_.op_arrow()).timeout_task_id == CancelableTaskManager::kInvalidTaskId {
            return true;
        }
        let cancelable_task_manager =
            Isolate::cancelable_task_manager((*(*this).async_state_.op_arrow()).isolate_for_async_waiters);
        let return_value = CancelableTaskManager::TryAbort(
            cancelable_task_manager,
            (*(*this).async_state_.op_arrow()).timeout_task_id,
        );
        (*(*this).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
        return_value != try_abort_result::kTaskRunning
    }

    pub unsafe fn NotifyWake(this: *mut Self) {
        // Lock the global mutex before notifying. We know that the mutex
        // will have been unlocked if we are currently waiting on the condition
        // variable. The mutex will not be locked if FutexEmulation::Wait hasn't
        // locked it yet. In that case, we set the interrupted_
        // flag to true, which will be tested after the mutex locked by a future wait.
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList())));
        // Set the flag first so a woken thread will see it set.
        (*this).interrupted_ = true;
        // if not waiting, this will not have any effect.
        ConditionVariable::NotifyOne(&raw mut (*this).cond_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTask {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAsyncWaiterPromisesTask_vtable {
    pub destroy: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub delete: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub Run: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
    pub RunInternal: unsafe fn(*mut ResolveAsyncWaiterPromisesTask),
}

pub static ResolveAsyncWaiterPromisesTask_VTABLE: rt::Const<(
    rt::VTable<ResolveAsyncWaiterPromisesTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ResolveAsyncWaiterPromisesTask_vtable {
            destroy: ResolveAsyncWaiterPromisesTask::dtor,
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: ResolveAsyncWaiterPromisesTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::dtor((p0 as *mut u8).sub(32) as *mut ResolveAsyncWaiterPromisesTask)
            },
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::dtor((p0 as *mut u8).sub(32) as *mut ResolveAsyncWaiterPromisesTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl ResolveAsyncWaiterPromisesTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr =
            &raw const ResolveAsyncWaiterPromisesTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const ResolveAsyncWaiterPromisesTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) { FutexEmulation::ResolveAsyncWaiterPromises((*this).isolate_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTask {
    pub base: CancelableTask,
    pub node_: *mut FutexWaitListNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncWaiterTimeoutTask_vtable {
    pub destroy: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub delete: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub Run: unsafe fn(*mut AsyncWaiterTimeoutTask),
    pub RunInternal: unsafe fn(*mut AsyncWaiterTimeoutTask),
}

pub static AsyncWaiterTimeoutTask_VTABLE: rt::Const<(
    rt::VTable<AsyncWaiterTimeoutTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncWaiterTimeoutTask_vtable {
            destroy: AsyncWaiterTimeoutTask::dtor,
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: AsyncWaiterTimeoutTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                AsyncWaiterTimeoutTask::dtor((p0 as *mut u8).sub(32) as *mut AsyncWaiterTimeoutTask)
            },
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::dtor((p0 as *mut u8).sub(32) as *mut AsyncWaiterTimeoutTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl AsyncWaiterTimeoutTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        cancelable_task_manager: *mut CancelableTaskManager,
        node: *mut FutexWaitListNode,
    ) {
        CancelableTask::ctor_CancelableTaskManager_ptr(this as *mut CancelableTask, cancelable_task_manager);
        (*this).base.base_Cancelable.vptr = &raw const AsyncWaiterTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const AsyncWaiterTimeoutTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).node_ = node;
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) { FutexEmulation::HandleAsyncWaiterTimeout((*this).node_); }
}

impl FutexEmulation {
    pub unsafe fn NotifyAsyncWaiter(node: *mut FutexWaitListNode) {
        let wait_list = GetWaitList();
        // Nullify the timeout time; this distinguishes timed out waiters from
        // woken up ones.
        (*(*node).async_state_.op_arrow()).timeout_time = TimeTicks::new();
        FutexWaitList::RemoveNode(wait_list, node);
        // Schedule a task for resolving the Promise. It's still possible that the
        // timeout task runs before the promise resolving task. In that case, the
        // timeout task will just ignore the node.
        let isolate_map: *mut SmallMap_7063 = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let it =
            SmallMap_7063::find(isolate_map, &raw const (*(*node).async_state_.op_arrow()).isolate_for_async_waiters);
        if SmallMap_7063_iterator::op_eq(&raw const it, SmallMap_7063::end(isolate_map)) {
            // This Isolate doesn't have other Promises to resolve at the moment.
            SmallMap_7063::insert(
                isolate_map,
                &pair_const_Isolate_ptr_HeadAndTail::new_Isolate_ptr_HeadAndTail_0(
                    &mut make_pair_Isolate_ptr_ref_HeadAndTail(
                        (*(*node).async_state_.op_arrow()).isolate_for_async_waiters,
                        FutexWaitList_HeadAndTail { head: node, tail: node },
                    ),
                ),
            );
            let mut task = make_unique_ddfc((*(*node).async_state_.op_arrow()).isolate_for_async_waiters);
            let _task = rt::guard(&raw mut task);
            TaskRunner::PostNonNestableTask(
                (*(*node).async_state_.op_arrow()).task_runner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_1cf7(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05b6f.p() }),
            );
        } else {
            // Add this Node into the existing list.
            (*node).prev_ = (*SmallMap_7063_iterator::op_arrow(&raw const it)).second.tail;
            (*(*SmallMap_7063_iterator::op_arrow(&raw const it)).second.tail).next_ = node;
            (*SmallMap_7063_iterator::op_arrow(&raw const it)).second.tail = node;
        }
    }
}

impl FutexWaitList {
    pub unsafe fn AddNode(this: *mut Self, node: *mut FutexWaitListNode) {
        let mut parts = SmallMap_e939::insert(
            &raw mut (*this).location_lists_,
            &pair_const_void_ptr_HeadAndTail::new_void_ptr_ref_HeadAndTail_0(
                (*node).wait_location_,
                FutexWaitList_HeadAndTail { head: node, tail: node },
            ),
        );
        let it: *mut SmallMap_e939_iterator = __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_f7034(&raw mut parts);
        let inserted: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_82512(&raw mut parts);
        if !*inserted {
            (*(*SmallMap_e939_iterator::op_arrow(it)).second.tail).next_ = node;
            (*node).prev_ = (*SmallMap_e939_iterator::op_arrow(it)).second.tail;
            (*SmallMap_e939_iterator::op_arrow(it)).second.tail = node;
        }
        Self::Verify(this);
    }

    pub unsafe fn RemoveNode(this: *mut Self, node: *mut FutexWaitListNode) {
        if (*node).prev_.is_null() && (*node).next_.is_null() {
            // If the node was the last one on its list, delete the whole list.
            let erased =
                SmallMap_e939::erase_void_ptr_ref(&raw mut (*this).location_lists_, &raw const (*node).wait_location_);
        } else if !(*node).prev_.is_null() && !(*node).next_.is_null() {
            // If we have both a successor and a predecessor, skip the lookup in the
            // list and just update those two nodes directly.
            (*(*node).prev_).next_ = (*node).next_;
            (*(*node).next_).prev_ = (*node).prev_;
            (*node).next_ = std::ptr::null_mut::<FutexWaitListNode>();
            (*node).prev_ = std::ptr::null_mut::<FutexWaitListNode>();
        } else {
            // Otherwise we have to lookup in the list to find the head and tail
            // pointers.
            let it = SmallMap_e939::find(&raw mut (*this).location_lists_, &raw const (*node).wait_location_);
            if !(*node).prev_.is_null() {
                (*(*node).prev_).next_ = std::ptr::null_mut::<FutexWaitListNode>();
                (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.tail = (*node).prev_;
                (*node).prev_ = std::ptr::null_mut::<FutexWaitListNode>();
            } else {
                (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.head = (*node).next_;
                (*(*node).next_).prev_ = std::ptr::null_mut::<FutexWaitListNode>();
                (*node).next_ = std::ptr::null_mut::<FutexWaitListNode>();
            }
        }
        Self::Verify(this);
    }
}

pub type WaitReturnValue = i32;
pub const kOk: WaitReturnValue = 0;
pub const kNotEqualValue: WaitReturnValue = 1;
pub const kTimedOut: WaitReturnValue = 2;

pub unsafe fn WaitJsTranslateReturn(isolate: *mut Isolate, res: Tagged_Object) -> Tagged_Object {
    if IsSmi_Tagged_Object(res) {
        let val = Smi::ToInt(res);
        match val {
            kOk => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).ok_string().base.base.base,
                );
            }
            kNotEqualValue => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).not_equal_string().base.base.base,
                );
            }
            kTimedOut => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).timed_out_string().base.base.base,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
    res
}

impl FutexEmulation {
    pub unsafe fn WaitJs32(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: i32,
        rel_timeout_ms: f64,
    ) -> Tagged_Object {
        let res = Self::Wait_i32(
            isolate,
            mode,
            array_buffer,
            addr,
            value,
            rel_timeout_ms,
            futex_emulation_call_type::kIsNotWasm,
        );
        WaitJsTranslateReturn(isolate, res)
    }

    pub unsafe fn WaitJs64(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: isize,
        rel_timeout_ms: f64,
    ) -> Tagged_Object {
        let res = Self::Wait_isize(
            isolate,
            mode,
            array_buffer,
            addr,
            value,
            rel_timeout_ms,
            futex_emulation_call_type::kIsNotWasm,
        );
        WaitJsTranslateReturn(isolate, res)
    }

    pub unsafe fn WaitWasm32(
        isolate: *mut Isolate,
        backing_store: *mut BackingStore,
        addr: usize,
        value: i32,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let wait_location = FutexWaitList::ToWaitLocation(backing_store, addr);
        Self::WaitSync_i32(
            isolate,
            wait_location,
            value,
            rel_timeout_ns >= 0,
            rel_timeout_ns,
            futex_emulation_call_type::kIsWasm,
        )
    }

    pub unsafe fn WaitWasm64(
        isolate: *mut Isolate,
        backing_store: *mut BackingStore,
        addr: usize,
        value: isize,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let wait_location = FutexWaitList::ToWaitLocation(backing_store, addr);
        Self::WaitSync_isize(
            isolate,
            wait_location,
            value,
            rel_timeout_ns >= 0,
            rel_timeout_ns,
            futex_emulation_call_type::kIsWasm,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSyncWaitScope {
    pub node_: *mut FutexWaitListNode,
}

impl rt::Destroy for InSyncWaitScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSyncWaitScope) { InSyncWaitScope::dtor(this) }
}

impl InSyncWaitScope {
    #[inline]
    pub unsafe fn new(node: *mut FutexWaitListNode) -> Self {
        let this = Self { node_: node };
        FutexWaitListNode::SetInSyncWait(this.node_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FutexWaitListNode::SetInSyncWait((*this).node_, false); }
}

impl FutexEmulation {
    pub unsafe fn WaitWasmManagedObject_i32(
        isolate: *mut Isolate,
        object: Tagged_HeapObject,
        offset: i32,
        waitqueue: Tagged_9b98,
        expected_value: i32,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState_7::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout: bool = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.op_add(rel_timeout);
        }
        let mut wait_list = Managed_FutexManagedObjectWaitList::ptr(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let loaded_control_value: i32 = __atomic_base_i32_0::load(
            &raw const (*(HeapObject::address(object.op_arrow()).wrapping_add(offset as usize) as *mut atomic_i32))
                .base
                .base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexManagedObjectWaitList_i32(
            isolate,
            Managed_FutexManagedObjectWaitList_Ptr::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional_void_ptr::new(),
        )
        .op_deref()
    }

    pub unsafe fn WaitWasmManagedObject_isize(
        isolate: *mut Isolate,
        object: Tagged_HeapObject,
        offset: i32,
        waitqueue: Tagged_9b98,
        expected_value: isize,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState_7::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout: bool = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.op_add(rel_timeout);
        }
        let mut wait_list = Managed_FutexManagedObjectWaitList::ptr(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let loaded_control_value: isize = __atomic_base_isize_0::load(
            &raw const (*(HeapObject::address(object.op_arrow()).wrapping_add(offset as usize) as *mut atomic_isize))
                .base
                .base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexManagedObjectWaitList_isize(
            isolate,
            Managed_FutexManagedObjectWaitList_Ptr::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional_void_ptr::new(),
        )
        .op_deref()
    }

    pub unsafe fn WaitWasmManagedObject_Tagged_Object(
        isolate: *mut Isolate,
        object: Tagged_HeapObject,
        offset: i32,
        waitqueue: Tagged_9b98,
        expected_value: Tagged_Object,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState_7::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let _wait_scope = rt::scoped(InSyncWaitScope::new(node));
        let use_timeout: bool = rel_timeout_ns >= 0;
        let mut timeout_time = TimeTicks::new();
        if use_timeout {
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.op_add(rel_timeout);
        }
        let mut wait_list = Managed_FutexManagedObjectWaitList::ptr(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let mut loaded_control_value = Tagged_Object::new();
        loaded_control_value = TaggedField_Object::SeqCst_Load(object, offset);
        Self::WaitSyncImpl_b835(
            isolate,
            Managed_FutexManagedObjectWaitList_Ptr::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            optional_void_ptr::new(),
        )
        .op_deref()
    }

    pub unsafe fn Wait_i32(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: i32,
        rel_timeout_ms: f64,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let mut use_timeout: bool = rel_timeout_ms != f64::INFINITY;
        let mut rel_timeout_ns: isize = -1;
        if use_timeout {
            // Convert to nanoseconds.
            let timeout_ns: f64 = rel_timeout_ms
                * TimeConstants::kNanosecondsPerMicrosecond as f64
                * TimeConstants::kMicrosecondsPerMillisecond as f64;
            if timeout_ns > isize::MAX as f64 {
                // 2**63 nanoseconds is 292 years. Let's just treat anything greater as
                // infinite.
                use_timeout = false;
            } else {
                rel_timeout_ns = rt::f64_to_isize(timeout_ns);
            }
        }
        if mode as i32 == Self::kSync as i32 {
            return Self::WaitSync_i32(
                isolate,
                FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.op_deref(), addr),
                value,
                use_timeout,
                rel_timeout_ns,
                call_type,
            );
        }
        Self::WaitAsync_i32(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }

    pub unsafe fn Wait_isize(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: isize,
        rel_timeout_ms: f64,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let mut use_timeout: bool = rel_timeout_ms != f64::INFINITY;
        let mut rel_timeout_ns: isize = -1;
        if use_timeout {
            // Convert to nanoseconds.
            let timeout_ns: f64 = rel_timeout_ms
                * TimeConstants::kNanosecondsPerMicrosecond as f64
                * TimeConstants::kMicrosecondsPerMillisecond as f64;
            if timeout_ns > isize::MAX as f64 {
                // 2**63 nanoseconds is 292 years. Let's just treat anything greater as
                // infinite.
                use_timeout = false;
            } else {
                rel_timeout_ns = rt::f64_to_isize(timeout_ns);
            }
        }
        if mode as i32 == Self::kSync as i32 {
            return Self::WaitSync_isize(
                isolate,
                FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.op_deref(), addr),
                value,
                use_timeout,
                rel_timeout_ns,
                call_type,
            );
        }
        Self::WaitAsync_isize(isolate, array_buffer, addr, value, use_timeout, rel_timeout_ns, call_type)
    }

    pub unsafe fn WaitSync_i32(
        isolate: *mut Isolate,
        wait_location: *mut rt::c_void,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState_7::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let wait_list = GetWaitList();
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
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
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.op_add(rel_timeout);
        }
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let p = wait_location as *mut atomic_i32;
        let loaded_value = __atomic_base_i32_0::load(&raw const (*p).base.base, memory_order_seq_cst);
        Self::WaitSyncImpl_FutexWaitList_i32(
            isolate,
            wait_list,
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            optional_void_ptr::new_void_ptr_ref_0(wait_location),
        )
        .op_deref()
    }

    pub unsafe fn WaitSync_isize(
        isolate: *mut Isolate,
        wait_location: *mut rt::c_void,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState_7::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let wait_list = GetWaitList();
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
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
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.op_add(rel_timeout);
        }
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let p = wait_location as *mut atomic_isize;
        let loaded_value = __atomic_base_isize_0::load(&raw const (*p).base.base, memory_order_seq_cst);
        Self::WaitSyncImpl_FutexWaitList_isize(
            isolate,
            wait_list,
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            optional_void_ptr::new_void_ptr_ref_0(wait_location),
        )
        .op_deref()
    }

    pub unsafe fn WaitSyncImpl_FutexManagedObjectWaitList_i32(
        isolate: *mut Isolate,
        wait_list: *mut FutexManagedObjectWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        mut wait_location: optional_void_ptr,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if loaded_value != value {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(kNotEqualValue),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location_ = *optional_void_ptr::op_deref(&raw mut wait_location);
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, true);
        FutexManagedObjectWaitList::AddNode(wait_list, node);
        loop {
            if (*node).interrupted_ {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted_ = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by HandleInterrupts.
                NoGarbageCollectionMutexGuard::Unlock(lock_guard);
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted_ will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to WaitFor(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = StackGuard::HandleInterrupts(
                    Isolate::stack_guard(isolate),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                NoGarbageCollectionMutexGuard::Lock(lock_guard);
                if IsExceptionHole(interrupt_object) {
                    result = direct_handle_Object(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted_ {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(kTimedOut),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout: TimeDelta = timeout_time.base.op_sub_TimeTicks(current_time);
                let wait_for_result = ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, false);
        FutexManagedObjectWaitList::RemoveNode(wait_list, node);
        result
    }

    pub unsafe fn WaitSyncImpl_FutexManagedObjectWaitList_isize(
        isolate: *mut Isolate,
        wait_list: *mut FutexManagedObjectWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        mut wait_location: optional_void_ptr,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if loaded_value != value {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(kNotEqualValue),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location_ = *optional_void_ptr::op_deref(&raw mut wait_location);
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, true);
        FutexManagedObjectWaitList::AddNode(wait_list, node);
        loop {
            if (*node).interrupted_ {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted_ = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by HandleInterrupts.
                NoGarbageCollectionMutexGuard::Unlock(lock_guard);
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted_ will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to WaitFor(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = StackGuard::HandleInterrupts(
                    Isolate::stack_guard(isolate),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                NoGarbageCollectionMutexGuard::Lock(lock_guard);
                if IsExceptionHole(interrupt_object) {
                    result = direct_handle_Object(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted_ {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(kTimedOut),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout: TimeDelta = timeout_time.base.op_sub_TimeTicks(current_time);
                let wait_for_result = ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, false);
        FutexManagedObjectWaitList::RemoveNode(wait_list, node);
        result
    }

    pub unsafe fn WaitSyncImpl_b835(
        isolate: *mut Isolate,
        wait_list: *mut FutexManagedObjectWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: Tagged_Object,
        loaded_value: Tagged_Object,
        mut wait_location: optional_void_ptr,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if loaded_value.base.op_ne_1_usize(value.base) {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(kNotEqualValue),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location_ = *optional_void_ptr::op_deref(&raw mut wait_location);
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, true);
        FutexManagedObjectWaitList::AddNode(wait_list, node);
        loop {
            if (*node).interrupted_ {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted_ = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by HandleInterrupts.
                NoGarbageCollectionMutexGuard::Unlock(lock_guard);
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted_ will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to WaitFor(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = StackGuard::HandleInterrupts(
                    Isolate::stack_guard(isolate),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                NoGarbageCollectionMutexGuard::Lock(lock_guard);
                if IsExceptionHole(interrupt_object) {
                    result = direct_handle_Object(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted_ {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(kTimedOut),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout: TimeDelta = timeout_time.base.op_sub_TimeTicks(current_time);
                let wait_for_result = ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, false);
        FutexManagedObjectWaitList::RemoveNode(wait_list, node);
        result
    }

    pub unsafe fn WaitSyncImpl_FutexWaitList_i32(
        isolate: *mut Isolate,
        wait_list: *mut FutexWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: i32,
        loaded_value: i32,
        mut wait_location: optional_void_ptr,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if loaded_value != value {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(kNotEqualValue),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location_ = *optional_void_ptr::op_deref(&raw mut wait_location);
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, true);
        FutexWaitList::AddNode(wait_list, node);
        loop {
            if (*node).interrupted_ {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted_ = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by HandleInterrupts.
                NoGarbageCollectionMutexGuard::Unlock(lock_guard);
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted_ will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to WaitFor(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = StackGuard::HandleInterrupts(
                    Isolate::stack_guard(isolate),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                NoGarbageCollectionMutexGuard::Lock(lock_guard);
                if IsExceptionHole(interrupt_object) {
                    result = direct_handle_Object(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted_ {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(kTimedOut),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout: TimeDelta = timeout_time.base.op_sub_TimeTicks(current_time);
                let wait_for_result = ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, false);
        FutexWaitList::RemoveNode(wait_list, node);
        result
    }

    pub unsafe fn WaitSyncImpl_FutexWaitList_isize(
        isolate: *mut Isolate,
        wait_list: *mut FutexWaitList,
        node: *mut FutexWaitListNode,
        lock_guard: *mut NoGarbageCollectionMutexGuard,
        use_timeout: bool,
        timeout_time: TimeTicks,
        value: isize,
        loaded_value: isize,
        mut wait_location: optional_void_ptr,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        if loaded_value != value {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(kNotEqualValue),
                isolate,
            ));
        }
        if wait_location.to_bool() {
            (*node).wait_location_ = *optional_void_ptr::op_deref(&raw mut wait_location);
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, true);
        FutexWaitList::AddNode(wait_list, node);
        loop {
            if (*node).interrupted_ {
                // Reset the interrupted flag while still holding the mutex.
                (*node).interrupted_ = false;
                // Unlock the mutex here to prevent deadlock from lock ordering between
                // mutex and mutexes locked by HandleInterrupts.
                NoGarbageCollectionMutexGuard::Unlock(lock_guard);
                // Because the mutex is unlocked, we have to be careful about not
                // dropping an interrupt. The notification can happen in three different
                // places:
                // 1) Before Wait is called: the notification will be dropped, but
                //    interrupted_ will be set to 1. This will be checked below.
                // 2) After interrupted has been checked here, but before mutex is
                //    acquired: interrupted is checked in a loop, with mutex locked.
                //    Because the wakeup signal also acquires mutex, we know it will not
                //    be able to notify until mutex is released below, when waiting on
                //    the condition variable.
                // 3) After the mutex is released in the call to WaitFor(): this
                //    notification will wake up the condition variable. node->waiting()
                //    will be false, so we'll loop and then check interrupts.
                let interrupt_object = StackGuard::HandleInterrupts(
                    Isolate::stack_guard(isolate),
                    stack_guard_interrupt_level::kAnyEffect,
                );
                NoGarbageCollectionMutexGuard::Lock(lock_guard);
                if IsExceptionHole(interrupt_object) {
                    result = direct_handle_Object(interrupt_object, isolate);
                    break;
                }
            }
            if (*node).interrupted_ {
                // An interrupt occurred while the mutex was unlocked. Don't wait yet.
                continue;
            }
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(kTimedOut),
                        isolate,
                    ));
                    break;
                }
                let time_until_timeout: TimeDelta = timeout_time.base.op_sub_TimeTicks(current_time);
                let wait_for_result = ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
        }
        atomic_bool::op_assign(&raw mut (*node).waiting_, false);
        FutexWaitList::RemoveNode(wait_list, node);
        result
    }
}

pub unsafe fn GetWeakGlobal_Context(ret: *mut Global_Context, isolate: *mut Isolate, object: Local_Context) {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    *ret = Global_Context::new_Context(v8_isolate, object);
    let _global = rt::guard(ret);
    PersistentBase_Context::SetWeak(ret as *mut PersistentBase_Context);
    _global.forget();
}

pub unsafe fn GetWeakGlobal_Promise(ret: *mut Global_Promise, isolate: *mut Isolate, object: Local_Promise) {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    *ret = Global_Promise::new_Promise(v8_isolate, object);
    let _global = rt::guard(ret);
    PersistentBase_Promise::SetWeak(ret as *mut PersistentBase_Promise);
    _global.forget();
}

impl FutexWaitListNode {
    pub unsafe fn ctor_weak_ptr_BackingStore(
        this: *mut Self,
        mut backing_store: weak_ptr_BackingStore,
        wait_location: *mut rt::c_void,
        promise: DirectHandle_JSPromise,
        isolate: *mut Isolate,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        ConditionVariable::ctor(&raw mut (*this).cond_);
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).wait_location_ = wait_location;
        (*this).waiting_ = atomic_bool::new_bool(true);
        (*this).interrupted_ = false;
        (*this).in_sync_wait_ = false;
        (*this).async_state_ = {
            rt::temp!(t_8, shared_ptr_TaskRunner);
            rt::temp!(t_4, Global_Promise);
            rt::temp!(t_6, Global_Context);
            *t_8.p() = Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
            );
            let a_2 = t_8.live();
            GetWeakGlobal_Promise(t_4.p(), isolate, Utils::ToLocal_DirectHandle_JSPromise(promise));
            let a_5 = t_4.live();
            GetWeakGlobal_Context(
                t_6.p(),
                isolate,
                Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate)),
            );
            let a_7 = t_6.live();
            make_unique_AsyncState_094c(isolate, a_2, &raw mut backing_store, a_5, a_7)
        };
    }
}

impl FutexEmulation {
    pub unsafe fn WaitAsync_i32(
        isolate: *mut Isolate,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability =
            DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(factory, DirectHandle_Object::new()));
        let mut result_kind: FutexEmulation_WaitAsync_i32_ResultKind = 0;
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.op_deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        let mut backing_store = weak_ptr_BackingStore::new_BackingStore_0(
            rt::scoped(JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().op_arrow().op_arrow())).0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        let wait_list = GetWaitList();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut atomic_i32;
            let loaded_value = __atomic_base_i32_0::load(&raw const (*p).base.base, memory_order_seq_cst);
            if loaded_value != value {
                result_kind = futex_emulation_wait_async_i32_result_kind::kNotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = futex_emulation_wait_async_i32_result_kind::kTimedOut;
            } else {
                result_kind = futex_emulation_wait_async_i32_result_kind::kAsync;
                let node: *mut FutexWaitListNode =
                    rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::ctor_weak_ptr_BackingStore(
                    node,
                    weak_ptr_BackingStore::__Cr_new_weak_ptr_BackingStore_ref_000ef(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state_.op_arrow()).timeout_time = TimeTicks::Now().base.op_add(rel_timeout);
                    let mut task = make_unique_e64c(
                        Isolate::cancelable_task_manager((*(*node).async_state_.op_arrow()).isolate_for_async_waiters),
                        node,
                    );
                    let _task = rt::guard(&raw mut task);
                    (*(*node).async_state_.op_arrow()).timeout_task_id =
                        Cancelable::id(&raw mut (*task.op_arrow()).base.base_Cancelable);
                    TaskRunner::PostNonNestableDelayedTask(
                        (*(*node).async_state_.op_arrow()).task_runner.op_arrow(),
                        __Cr_unique_ptr_Task_abff1::new_5078(&raw mut task),
                        TimeDelta::InSecondsF(&raw const rel_timeout),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_2a6d7.p(),
                        }),
                    );
                }
                FutexWaitList::AddNode(wait_list, node);
            }
        }
        match result_kind {
            futex_emulation_wait_async_i32_result_kind::kNotEqual => {
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_False(FactoryBase_Factory::false_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::not_equal_string(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_i32_result_kind::kTimedOut => {
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_False(FactoryBase_Factory::false_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::timed_out_string(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_i32_result_kind::kAsync => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
                let mut promises = DirectHandle_OrderedHashSet::new_Tagged_OrderedHashSet(
                    Context::atomics_waitasync_promises(
                        native_context.op_arrow().op_arrow().op_arrow() as *const Context
                    ),
                    isolate,
                );
                promises = OrderedHashSet::Add_DirectHandle(
                    isolate,
                    promises,
                    DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(promise_capability),
                )
                .ToHandleChecked();
                Context::set_atomics_waitasync_promises(
                    native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                    promises.op_deref(),
                );
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_True(FactoryBase_Factory::true_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(promise_capability), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
            _ => {}
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
    }

    pub unsafe fn WaitAsync_isize(
        isolate: *mut Isolate,
        array_buffer: DirectHandle_JSArrayBuffer,
        addr: usize,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability =
            DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(factory, DirectHandle_Object::new()));
        let mut result_kind: FutexEmulation_WaitAsync_isize_ResultKind = 0;
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.op_deref(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        let mut backing_store = weak_ptr_BackingStore::new_BackingStore_0(
            rt::scoped(JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().op_arrow().op_arrow())).0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        let wait_list = GetWaitList();
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut atomic_isize;
            let loaded_value = __atomic_base_isize_0::load(&raw const (*p).base.base, memory_order_seq_cst);
            if loaded_value != value {
                result_kind = futex_emulation_wait_async_isize_result_kind::kNotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = futex_emulation_wait_async_isize_result_kind::kTimedOut;
            } else {
                result_kind = futex_emulation_wait_async_isize_result_kind::kAsync;
                let node: *mut FutexWaitListNode =
                    rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::ctor_weak_ptr_BackingStore(
                    node,
                    weak_ptr_BackingStore::__Cr_new_weak_ptr_BackingStore_ref_000ef(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state_.op_arrow()).timeout_time = TimeTicks::Now().base.op_add(rel_timeout);
                    let mut task = make_unique_e64c(
                        Isolate::cancelable_task_manager((*(*node).async_state_.op_arrow()).isolate_for_async_waiters),
                        node,
                    );
                    let _task = rt::guard(&raw mut task);
                    (*(*node).async_state_.op_arrow()).timeout_task_id =
                        Cancelable::id(&raw mut (*task.op_arrow()).base.base_Cancelable);
                    TaskRunner::PostNonNestableDelayedTask(
                        (*(*node).async_state_.op_arrow()).task_runner.op_arrow(),
                        __Cr_unique_ptr_Task_abff1::new_5078(&raw mut task),
                        TimeDelta::InSecondsF(&raw const rel_timeout),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_a912e.p(),
                        }),
                    );
                }
                FutexWaitList::AddNode(wait_list, node);
            }
        }
        match result_kind {
            futex_emulation_wait_async_isize_result_kind::kNotEqual => {
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_False(FactoryBase_Factory::false_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::not_equal_string(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_isize_result_kind::kTimedOut => {
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_False(FactoryBase_Factory::false_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::timed_out_string(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_isize_result_kind::kAsync => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
                let mut promises = DirectHandle_OrderedHashSet::new_Tagged_OrderedHashSet(
                    Context::atomics_waitasync_promises(
                        native_context.op_arrow().op_arrow().op_arrow() as *const Context
                    ),
                    isolate,
                );
                promises = OrderedHashSet::Add_DirectHandle(
                    isolate,
                    promises,
                    DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(promise_capability),
                )
                .ToHandleChecked();
                Context::set_atomics_waitasync_promises(
                    native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                    promises.op_deref(),
                );
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::async_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_True(FactoryBase_Factory::true_value(factory as *mut FactoryBase_Factory)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(result), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(promise_capability), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
            _ => {}
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
    }
}

pub type FutexEmulation_WaitAsync_isize_ResultKind = i32;
pub mod futex_emulation_wait_async_isize_result_kind {
    pub const kNotEqual: i32 = 0;
    pub const kTimedOut: i32 = 1;
    pub const kAsync: i32 = 2;
}

pub type FutexEmulation_WaitAsync_i32_ResultKind = i32;
pub mod futex_emulation_wait_async_i32_result_kind {
    pub const kNotEqual: i32 = 0;
    pub const kTimedOut: i32 = 1;
    pub const kAsync: i32 = 2;
}

impl FutexEmulation {
    pub unsafe fn Wake_Tagged_JSArrayBuffer(
        array_buffer: Tagged_JSArrayBuffer,
        addr: usize,
        num_waiters_to_wake: u32,
    ) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        Self::Wake_void_ptr(wait_location, num_waiters_to_wake)
    }

    pub unsafe fn Wake_void_ptr(wait_location: *mut rt::c_void, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let location_lists: *mut SmallMap_e939 = &raw mut (*wait_list).location_lists_;
        let it = SmallMap_e939::find(location_lists, &raw const wait_location);
        if SmallMap_e939_iterator::op_eq(&raw const it, SmallMap_e939::end(location_lists)) {
            return num_waiters_woken;
        }
        let mut node = (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                node = (*node).next_;
                continue;
            }
            // Relying on wait_location_ here is not enough, since we need to guard
            // against the case where the BackingStore of the node has been deleted
            // during an async wait and a new BackingStore recreated in the same memory
            // area. Note that sync wait always keeps the backing store alive.
            // It is sufficient to check whether the node's backing store is expired
            // (and consider this a non-match). If it is not expired, it must be
            // identical to the backing store from which wait_location was computed by
            // the caller. In that case, the current context holds the arraybuffer and
            // backing store alive during this call, so it can not expire while we
            // execute this code.
            let matching_backing_store: bool =
                !FutexWaitListNode::IsAsync(node) || !(*(*node).async_state_.op_arrow()).backing_store.expired();
            if matching_backing_store {
                atomic_bool::op_assign(&raw mut (*node).waiting_, false);
                // Retrieve the next node to iterate before calling NotifyAsyncWaiter,
                // since NotifyAsyncWaiter will take the node out of the linked list.
                let next_node = (*node).next_;
                if FutexWaitListNode::IsAsync(node) {
                    Self::NotifyAsyncWaiter(node);
                } else {
                    // WaitSync will remove the node from the list.
                    ConditionVariable::NotifyOne(&raw mut (*node).cond_);
                }
                node = next_node;
                if num_waiters_to_wake != Self::kWakeAll {
                    num_waiters_to_wake = num_waiters_to_wake.wrapping_sub(1);
                }
                num_waiters_woken = num_waiters_woken.wrapping_add(1);
                continue;
            }
            // Retrieve the next node to iterate before calling NotifyAsyncWaiter, since
            // NotifyAsyncWaiter takes the node out of this list and re-links it onto
            // another one, clobbering node->next_.
            let next_node = (*node).next_;
            if (*(*node).async_state_.op_arrow()).timeout_time.base.IsNull() {
                (*(*node).async_state_.op_arrow()).waiting_for_main_thread_cleanup = true;
                atomic_bool::op_assign(&raw mut (*node).waiting_, false);
                // This will schedule a task to call ResolveAsyncWaiterPromises, which
                // will then delete the node.
                Self::NotifyAsyncWaiter(node);
            }
            node = next_node;
        }
        num_waiters_woken
    }

    pub unsafe fn Wake(raw_waitqueue: usize, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let managed = Cast_63ea(Tagged_Object::new_usize(raw_waitqueue), SourceLocation::CurrentIfDebug());
        let mut wait_list = Managed_FutexManagedObjectWaitList::ptr(managed.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList())));
        let mut node = (*Managed_FutexManagedObjectWaitList_Ptr::op_arrow(&raw mut wait_list)).head_;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                node = (*node).next_;
                continue;
            }
            atomic_bool::op_assign(&raw mut (*node).waiting_, false);
            // WaitSyncImpl will remove the node from the list.
            ConditionVariable::NotifyOne(&raw mut (*node).cond_);
            node = (*node).next_;
            if num_waiters_to_wake != Self::kWakeAll {
                num_waiters_to_wake = num_waiters_to_wake.wrapping_sub(1);
            }
            num_waiters_woken = num_waiters_woken.wrapping_add(1);
        }
        num_waiters_woken
    }

    pub unsafe fn CleanupAsyncWaiterPromise(node: *mut FutexWaitListNode) {
        let isolate = (*(*node).async_state_.op_arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        if !(*(*node).async_state_.op_arrow()).promise.base.base.IsEmpty() {
            let promise = Cast_JSPromise_JSPromise_DirectHandle(
                Utils::OpenDirectHandle_Promise_ptr(
                    Local_Promise::op_deref(&PersistentBase_Promise::Get(
                        &raw const (*(*node).async_state_.op_arrow()).promise.base,
                        v8_isolate,
                    )),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let native_context = Cast_NativeContext_9eda(
                Utils::OpenDirectHandle_Context_ptr(
                    Local_Context::op_deref(&PersistentBase_Context::Get(
                        &raw const (*(*node).async_state_.op_arrow()).native_context.base,
                        v8_isolate,
                    )),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            // Remove the Promise from the NativeContext's set.
            let mut promises = DirectHandle_OrderedHashSet::new_Tagged_OrderedHashSet(
                Context::atomics_waitasync_promises(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
                isolate,
            );
            let was_deleted = OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                promises.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base),
            );
            promises = OrderedHashTable_OrderedHashSet_1::Shrink_DirectHandle(isolate, promises);
            Context::set_atomics_waitasync_promises(
                native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                promises.op_deref(),
            );
        }
    }

    pub unsafe fn ResolveAsyncWaiterPromise(node: *mut FutexWaitListNode) {
        let isolate = (*(*node).async_state_.op_arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        // Using the CancelableTaskManager here is OK since the Isolate is guaranteed
        // to be alive - FutexEmulation::IsolateDeinit removes all FutexWaitListNodes
        // owned by an Isolate which is going to die.
        let success = FutexWaitListNode::CancelTimeoutTask(node);
        if (*(*node).async_state_.op_arrow()).waiting_for_main_thread_cleanup {
            // The node was determined to be unnecessary by Wake (e.g. because the
            // context died or backing store was deleted). Thus no further action is
            // necessary, we shouldn't resolve the promise.
            return;
        }
        if !(*(*node).async_state_.op_arrow()).promise.base.base.IsEmpty() {
            let native_context = PersistentBase_Context::Get(
                &raw const (*(*node).async_state_.op_arrow()).native_context.base,
                v8_isolate,
            );
            let mut contextScope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut contextScope, native_context);
            let _contextScope = rt::guard(&raw mut contextScope);
            let promise = DirectHandle_JSPromise::new_JSPromise(Cast_JSPromise_JSPromise_Handle(
                Utils::OpenHandle_Promise_ptr(
                    Local_Promise::op_deref(&PersistentBase_Promise::Get(
                        &raw const (*(*node).async_state_.op_arrow()).promise.base,
                        v8_isolate,
                    )),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            let mut result_string = DirectHandle_String_::new();
            // When waiters are notified, their timeout_time is reset. Having a
            // non-zero timeout_time here means the waiter timed out.
            if !(*(*node).async_state_.op_arrow()).timeout_time.base.op_eq(TimeTicks::new().base) {
                result_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::timed_out_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            } else {
                result_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::ok_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            let resolve_result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(JSPromise::Resolve(
                promise,
                DirectHandle_Object::new_String__DirectHandle_String_(result_string),
            ));
        }
    }

    pub unsafe fn ResolveAsyncWaiterPromises(isolate: *mut Isolate) {
        let wait_list = GetWaitList();
        let mut node = std::ptr::null_mut::<FutexWaitListNode>();
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            let isolate_map: *mut SmallMap_7063 = &raw mut (*wait_list).isolate_promises_to_resolve_;
            let it = SmallMap_7063::find(isolate_map, &raw const isolate);
            node = (*SmallMap_7063_iterator::op_arrow(&raw const it)).second.head;
            SmallMap_7063::erase(isolate_map, &raw const it);
        }
        // The list of nodes starting from "node" are no longer on any list, so it's
        // ok to iterate them without holding the mutex. We also need to not hold the
        // mutex while calling CleanupAsyncWaiterPromise, since it may allocate
        // memory.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        while !node.is_null() {
            if !Isolate::is_execution_terminating(isolate) {
                Self::ResolveAsyncWaiterPromise(node);
            }
            Self::CleanupAsyncWaiterPromise(node);
            node = FutexWaitList::DeleteAsyncWaiterNode(node);
        }
    }

    pub unsafe fn HandleAsyncWaiterTimeout(node: *mut FutexWaitListNode) {
        let wait_list = GetWaitList();
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            (*(*node).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
            if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                // If the Node is not waiting, it's already scheduled to have its Promise
                // resolved. Ignore the timeout.
                return;
            }
            FutexWaitList::RemoveNode(wait_list, node);
        }
        // "node" has been taken out of the lists, so it's ok to access it without
        // holding the mutex. We also need to not hold the mutex while calling
        // CleanupAsyncWaiterPromise, since it may allocate memory.
        let _handle_scope = rt::scoped(HandleScope::new((*(*node).async_state_.op_arrow()).isolate_for_async_waiters));
        Self::ResolveAsyncWaiterPromise(node);
        Self::CleanupAsyncWaiterPromise(node);
        if !node.is_null() {
            FutexWaitListNode::dtor(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
    }

    pub unsafe fn IsolateDeinit(isolate: *mut Isolate) {
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        // Iterate all locations to find nodes belonging to "isolate" and delete them.
        // The Isolate is going away; don't bother cleaning up the Promises in the
        // NativeContext. Also we don't need to cancel the timeout tasks, since they
        // will be cancelled by Isolate::Deinit.
        let location_lists: *mut SmallMap_e939 = &raw mut (*wait_list).location_lists_;
        let mut it = SmallMap_e939::begin(location_lists);
        while !SmallMap_e939_iterator::op_eq(&raw const it, SmallMap_e939::end(location_lists)) {
            let head: *mut *mut FutexWaitListNode =
                &raw mut (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.head;
            let tail: *mut *mut FutexWaitListNode =
                &raw mut (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.tail;
            FutexWaitList::DeleteNodesForIsolate(isolate, head, tail);
            if (*head).is_null() {
                it = SmallMap_e939::erase(location_lists, &raw const it);
            } else {
                SmallMap_e939_iterator::op_inc(&raw mut it);
            }
        }
        let isolate_map: *mut SmallMap_7063 = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let mut it = SmallMap_7063::find(isolate_map, &raw const isolate);
        if !SmallMap_7063_iterator::op_eq(&raw const it, SmallMap_7063::end(isolate_map)) {
            let mut node = (*SmallMap_7063_iterator::op_arrow(&raw const it)).second.head;
            while !node.is_null() {
                (*(*node).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
                node = FutexWaitList::DeleteAsyncWaiterNode(node);
            }
            SmallMap_7063::erase(isolate_map, &raw const it);
        }
        FutexWaitList::Verify(wait_list);
    }

    pub unsafe fn NumWaitersForTesting(array_buffer: Tagged_JSArrayBuffer, addr: usize) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let location_lists: *mut SmallMap_e939 = &raw mut (*wait_list).location_lists_;
        let it = SmallMap_e939::find(location_lists, &raw const wait_location);
        if SmallMap_e939_iterator::op_eq(&raw const it, SmallMap_e939::end(location_lists)) {
            return num_waiters;
        }
        let mut node = (*SmallMap_e939_iterator::op_arrow(&raw const it)).second.head;
        while !node.is_null() {
            'next: {
                if !__atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                    break 'next;
                }
                if FutexWaitListNode::IsAsync(node) {
                    if (*(*node).async_state_.op_arrow()).backing_store.expired() {
                        break 'next;
                    }
                }
                num_waiters = num_waiters.wrapping_add(1);
            }
            node = (*node).next_;
        }
        num_waiters
    }

    pub unsafe fn NumUnresolvedAsyncPromisesForTesting(array_buffer: Tagged_JSArrayBuffer, addr: usize) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let isolate_map: *mut SmallMap_7063 = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let mut begin_1 = SmallMap_7063::begin(isolate_map);
        let end_1 = SmallMap_7063::end(isolate_map);
        while !SmallMap_7063_iterator::op_eq(&raw const begin_1, end_1) {
            let it: *const pair_const_Isolate_ptr_HeadAndTail = SmallMap_7063_iterator::op_deref(&raw const begin_1);
            let mut node = (*it).second.head;
            while !node.is_null() {
                'next: {
                    if __atomic_base_bool_0::to_bool(&raw const (*node).waiting_.base) {
                        break 'next;
                    }
                    if wait_location != (*node).wait_location_ {
                        break 'next;
                    }
                    if (*(*node).async_state_.op_arrow()).backing_store.expired() {
                        break 'next;
                    }
                    num_waiters = num_waiters.wrapping_add(1);
                }
                node = (*node).next_;
            }
            SmallMap_7063_iterator::op_inc(&raw mut begin_1);
        }
        num_waiters
    }
}

impl FutexWaitList {
    pub unsafe fn Verify(this: *const Self) {}

    pub unsafe fn NodeIsOnList(node: *mut FutexWaitListNode, head: *mut FutexWaitListNode) -> bool {
        let mut n = head;
        while !n.is_null() {
            if n == node {
                return true;
            }
            n = (*n).next_;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitListNode {
    pub cond_: ConditionVariable,
    // prev_ and next_ are protected by `GetWaitList()::mutex()`.
    pub prev_: *mut FutexWaitListNode,
    pub next_: *mut FutexWaitListNode,
    // The memory location the FutexWaitListNode is waiting on. Equals
    // backing_store_->buffer_start() + wait_addr at FutexWaitListNode creation
    // time. This address is used find the node in the per-location list, or to
    // remove it.
    // Note that during an async wait the BackingStore might get deleted while
    // this node is alive.
    pub wait_location_: *mut rt::c_void,
    // waiting_ is std::atomic<bool> to allow safe relaxed reads outside mutex
    // locks.
    pub waiting_: atomic_bool,
    pub interrupted_: bool,
    // in_sync_wait_ tracks whether the isolate thread is executing inside a
    // WaitSync scope. Modified exclusively by the isolate thread itself.
    pub in_sync_wait_: bool,
    // State used for an async wait; nullptr on sync waits.
    pub async_state_: unique_ptr_AsyncState,
}

impl FutexWaitListNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AsyncState::dtor(&raw mut (*this).async_state_);
        ConditionVariable::dtor(&raw mut (*this).cond_);
    }

    // Create a sync FutexWaitListNode.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConditionVariable::ctor(&raw mut (*this).cond_);
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).wait_location_ = std::ptr::null_mut::<rt::c_void>();
        (*this).waiting_ = atomic_bool::new_bool(false);
        (*this).interrupted_ = false;
        (*this).in_sync_wait_ = false;
        (*this).async_state_ = unique_ptr_AsyncState::new_default_delete_AsyncState_0();
    }

    #[inline]
    pub unsafe fn IsAsync(this: *const Self) -> bool {
        !op_eq_AsyncState_4e35((*this).async_state_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn IsInSyncWait(this: *const Self) -> bool { (*this).in_sync_wait_ }

    #[inline]
    pub unsafe fn SetInSyncWait(this: *mut Self, v: bool) { (*this).in_sync_wait_ = v; }
}

// Async wait requires substantially more information than synchronous wait.
// Hence store that additional information in a heap-allocated struct to make
// it more obvious that this will only be needed for the async case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitListNode_AsyncState {
    pub isolate_for_async_waiters: *mut Isolate,
    pub task_runner: shared_ptr_TaskRunner,
    // The backing store on which we are waiting might die in an async wait.
    // We keep a weak_ptr to verify during a wake operation that the original
    // backing store is still mapped to that address.
    pub backing_store: weak_ptr_BackingStore,
    // Weak Global handle. Must not be synchronously resolved by a non-owner
    // Isolate.
    pub promise: Global_Promise,
    // Weak Global handle.
    pub native_context: Global_Context,
    // If timeout_time_ is base::TimeTicks(), this async waiter doesn't have a
    // timeout or has already been notified. Values other than base::TimeTicks()
    // are used for async waiters with an active timeout.
    pub timeout_time: TimeTicks,
    // The task ID of the timeout task.
    pub timeout_task_id: usize,
    // True if the node is ready to be deleted (has to happen on the main
    // thread).
    pub waiting_for_main_thread_cleanup: bool,
}

impl FutexWaitListNode_AsyncState {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        mut task_runner: shared_ptr_TaskRunner,
        mut backing_store: weak_ptr_BackingStore,
        promise: *mut Global_Promise,
        native_context: *mut Global_Context,
    ) {
        let _task_runner = rt::guard(&raw mut task_runner);
        let _backing_store = rt::guard(&raw mut backing_store);
        (*this).isolate_for_async_waiters = isolate;
        (*this).task_runner = shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_f4865(&raw mut task_runner);
        (*this).backing_store = weak_ptr_BackingStore::__Cr_new_weak_ptr_BackingStore_ref_000ef(&raw mut backing_store);
        Global_Promise::ctor(&raw mut (*this).promise, promise);
        Global_Context::ctor(&raw mut (*this).native_context, native_context);
        (*this).timeout_time = TimeTicks::new();
        (*this).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
        (*this).waiting_for_main_thread_cleanup = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Context::dtor(&raw mut (*this).native_context);
        Global_Promise::dtor(&raw mut (*this).promise);
        weak_ptr_BackingStore::dtor(&raw mut (*this).backing_store);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexManagedObjectWaitList {
    pub head_: *mut FutexWaitListNode,
    pub tail_: *mut FutexWaitListNode,
}

impl FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { head_: std::ptr::null_mut::<FutexWaitListNode>(), tail_: std::ptr::null_mut::<FutexWaitListNode>() }
    }

    #[inline]
    pub unsafe fn AddNode(this: *mut Self, node: *mut FutexWaitListNode) {
        if (*this).head_.is_null() {
            (*this).tail_ = node;
            (*this).head_ = (*this).tail_;
        } else {
            (*(*this).tail_).next_ = node;
            (*node).prev_ = (*this).tail_;
            (*node).next_ = std::ptr::null_mut::<FutexWaitListNode>();
            (*this).tail_ = node;
        }
    }

    #[inline]
    pub unsafe fn RemoveNode(this: *mut Self, node: *mut FutexWaitListNode) {
        if !(*node).prev_.is_null() {
            (*(*node).prev_).next_ = (*node).next_;
        } else {
            (*this).head_ = (*node).next_;
        }
        if !(*node).next_.is_null() {
            (*(*node).next_).prev_ = (*node).prev_;
        } else {
            (*this).tail_ = (*node).prev_;
        }
        (*node).next_ = std::ptr::null_mut::<FutexWaitListNode>();
        (*node).prev_ = std::ptr::null_mut::<FutexWaitListNode>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexEmulation {
    pub _empty: u8,
}

pub type FutexEmulation_WaitMode = u32;
impl FutexEmulation {
    pub const kSync: FutexEmulation_WaitMode = 0;
    pub const kAsync: FutexEmulation_WaitMode = 1;
}

pub type FutexEmulation_CallType = i32;
pub mod futex_emulation_call_type {
    pub const kIsNotWasm: i32 = 0;
    pub const kIsWasm: i32 = 1;
}

impl FutexEmulation {
    // Pass to Wake() to wake all waiters.
    pub const kWakeAll: u32 = u32::MAX;
}
