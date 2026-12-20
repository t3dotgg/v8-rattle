// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_internal::kWasmFutexManagedObjectWaitListTag;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable};
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7, atomic_i32, atomic_isize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_Task_abff1, op_eq, unique_ptr_AsyncState,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_05b6f, __Cr_source_location___impl_value_2a6d7,
    __Cr_source_location___impl_value_a912e, source_location,
};
use crate::src::api::api::Utils;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::small_map::{SmallMap_7063, SmallMap_7063_iterator, SmallMap_e939, SmallMap_e939_iterator};
use crate::src::common::assert_scope::NoGarbageCollectionMutexGuard;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_AsyncState_094c, make_unique_AsyncWaiterTimeoutTask_0, make_unique_ResolveAsyncWaiterPromisesTask_0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::execution::vm_state::VMState;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_Object, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True};
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, CancelableTaskManager, try_abort_result};
use rt::offset_of;

/// A {FutexWaitList} manages all contexts waiting (synchronously or
/// asynchronously) on any address.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitList {
    /// `mutex` protects the composition of the fields below (i.e. no elements may
    /// be added or removed without holding this mutex), as well as the `waiting_`
    /// and `interrupted_` fields for each individual list node that is currently
    /// part of the list. It must be the mutex used together with the `cond_`
    /// condition variable of such nodes.
    pub mutex_: Mutex,
    /// Location inside a shared buffer -> linked list of Nodes waiting on that
    /// location.
    /// As long as the map does not grow beyond 16 entries, there is no dynamic
    /// allocation and deallocation happening in wait or wake, which reduces the
    /// time spend in the critical section.
    pub location_lists_: SmallMap_e939,
    /// Isolate* -> linked list of Nodes which are waiting for their Promises to
    /// be resolved.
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
        array_buffer: internal_Tagged_c3d49<JSArrayBuffer>,
        addr: usize,
    ) -> *mut rt::c_void {
        // Use the cheaper JSArrayBuffer::backing_store() accessor, but DCHECK that
        // it matches the start of the JSArrayBuffer::GetBackingStore().
        (JSArrayBuffer::backing_store(array_buffer.op_arrow()) as *mut u8).add(addr) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn ToWaitLocation(backing_store: *mut BackingStore, addr: usize) -> *mut rt::c_void {
        (BackingStore::buffer_start(backing_store) as *mut u8).add(addr) as *mut rt::c_void
    }

    /// Deletes "node" and returns the next node of its list.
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

/// {GetWaitList} returns the lazily initialized global wait list.
pub static GetWaitList_object: rt::Global<LeakyObject<FutexWaitList>> = rt::Global::zeroed();

pub static GetWaitList_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetWaitList() -> *mut FutexWaitList {
    // {GetWaitList} returns the lazily initialized global wait list.
    if GetWaitList_object_guard.begin() {
        LeakyObject::<FutexWaitList>::base_ctor_233_6658a(GetWaitList_object.p());
        GetWaitList_object_guard.end();
    }
    LeakyObject::<FutexWaitList>::base_get_79fc9(GetWaitList_object.p())
}

impl FutexWaitListNode {
    /// Returns false if the cancelling failed, true otherwise.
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
        offset_to_top: -(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_Task))
                        as *mut ResolveAsyncWaiterPromisesTask,
                )
            },
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_Task))
                        as *mut ResolveAsyncWaiterPromisesTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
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
        offset_to_top: -(offset_of!(AsyncWaiterTimeoutTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                AsyncWaiterTimeoutTask::dtor((p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_Task))
                    as *mut AsyncWaiterTimeoutTask)
            },
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::dtor((p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_Task))
                    as *mut AsyncWaiterTimeoutTask);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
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
        // This function can run in any thread.

        let wait_list = GetWaitList();
        // Nullify the timeout time; this distinguishes timed out waiters from
        // woken up ones.
        (*(*node).async_state_.op_arrow()).timeout_time = TimeTicks::new();
        FutexWaitList::RemoveNode(wait_list, node);
        // Schedule a task for resolving the Promise. It's still possible that the
        // timeout task runs before the promise resolving task. In that case, the
        // timeout task will just ignore the node.
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let it =
            SmallMap_7063::find(isolate_map, &raw const (*(*node).async_state_.op_arrow()).isolate_for_async_waiters);
        if SmallMap_7063_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_7063::base_end_fbda3(isolate_map),
        ) {
            // This Isolate doesn't have other Promises to resolve at the moment.
            SmallMap_7063::insert_pair_const_Isolate_ptr_HeadAndTail_ref(
                isolate_map,
                &pair::<*mut Isolate, FutexWaitList_HeadAndTail>::__Cr_new_T_185_30cfb(
                    &mut __Cr_make_pair_T_T_525_9be21::<*mut Isolate, FutexWaitList_HeadAndTail>(
                        (*(*node).async_state_.op_arrow()).isolate_for_async_waiters,
                        FutexWaitList_HeadAndTail { head: node, tail: node },
                    ),
                ),
            );
            let mut task = make_unique_ResolveAsyncWaiterPromisesTask_0(
                (*(*node).async_state_.op_arrow()).isolate_for_async_waiters,
            );
            let _task = rt::guard(&raw mut task);
            TaskRunner::PostNonNestableTask(
                (*(*node).async_state_.op_arrow()).task_runner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_1cf7(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05b6f.p() }),
            );
        } else {
            // Add this Node into the existing list.
            (*node).prev_ = (*SmallMap_7063_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail;
            (*(*SmallMap_7063_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail).next_ = node;
            (*SmallMap_7063_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail = node;
        }
    }
}

impl FutexWaitList {
    pub unsafe fn AddNode(this: *mut Self, node: *mut FutexWaitListNode) {
        let pair { first: it, second: inserted } = SmallMap_e939::insert(
            &raw mut (*this).location_lists_,
            &pair::<*mut rt::c_void, FutexWaitList_HeadAndTail>::__Cr_new_T_T_155_a811d(
                (*node).wait_location_,
                FutexWaitList_HeadAndTail { head: node, tail: node },
            ),
        );
        if !inserted {
            (*(*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail).next_ = node;
            (*node).prev_ = (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail;
            (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail = node;
        }
        Self::Verify(this);
    }

    pub unsafe fn RemoveNode(this: *mut Self, node: *mut FutexWaitListNode) {
        if (*node).prev_.is_null() && (*node).next_.is_null() {
            // If the node was the last one on its list, delete the whole list.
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
                (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail = (*node).prev_;
                (*node).prev_ = std::ptr::null_mut::<FutexWaitListNode>();
            } else {
                (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.head = (*node).next_;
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
    /// Check that array_buffer[addr] == value, and return "not-equal" if not. If
    /// they are equal, block execution on |isolate|'s thread until woken via
    /// |Wake|, or when the time given in |rel_timeout_ms| elapses. Note that
    /// |rel_timeout_ms| can be Infinity.
    /// If woken, return "ok", otherwise return "timed-out". The initial check and
    /// the decision to wait happen atomically.
    pub unsafe fn WaitJs32(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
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

    /// An version of WaitJs32 for int64_t values.
    pub unsafe fn WaitJs64(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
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
        waitqueue: internal_Tagged_c3d49<Managed<FutexManagedObjectWaitList>>,
        expected_value: i32,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState::<7>::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
        }
        let mut wait_list =
            Managed::<FutexManagedObjectWaitList>::ptr::<{ kWasmFutexManagedObjectWaitListTag }>(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let loaded_control_value = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(HeapObject::address(object.op_arrow()).wrapping_add(offset as usize) as *mut atomic_i32))
                .base
                .base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexManagedObjectWaitList_i32(
            isolate,
            Managed_Ptr::<FutexManagedObjectWaitList>::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            __Cr_optional_15d95::<*mut rt::c_void>::__Cr_new_192e9(),
        )
        .internal_op_deref_const_1a7e3()
    }

    pub unsafe fn WaitWasmManagedObject_isize(
        isolate: *mut Isolate,
        object: Tagged_HeapObject,
        offset: i32,
        waitqueue: internal_Tagged_c3d49<Managed<FutexManagedObjectWaitList>>,
        expected_value: isize,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState::<7>::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
        }
        let mut wait_list =
            Managed::<FutexManagedObjectWaitList>::ptr::<{ kWasmFutexManagedObjectWaitListTag }>(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let loaded_control_value = <__Cr___atomic_base_65f19<isize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(HeapObject::address(object.op_arrow()).wrapping_add(offset as usize) as *mut atomic_isize))
                .base
                .base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexManagedObjectWaitList_isize(
            isolate,
            Managed_Ptr::<FutexManagedObjectWaitList>::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            __Cr_optional_15d95::<*mut rt::c_void>::__Cr_new_192e9(),
        )
        .internal_op_deref_const_1a7e3()
    }

    pub unsafe fn WaitWasmManagedObject_Tagged_Object(
        isolate: *mut Isolate,
        object: Tagged_HeapObject,
        offset: i32,
        waitqueue: internal_Tagged_c3d49<Managed<FutexManagedObjectWaitList>>,
        expected_value: Tagged_Object,
        rel_timeout_ns: isize,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState::<7>::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            let current_time = TimeTicks::Now();
            timeout_time = current_time.base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
        }
        let mut wait_list =
            Managed::<FutexManagedObjectWaitList>::ptr::<{ kWasmFutexManagedObjectWaitListTag }>(waitqueue.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList()));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let loaded_control_value = <TaggedField<Object>>::SeqCst_Load(object, offset);
        Self::WaitSyncImpl_b835(
            isolate,
            Managed_Ptr::<FutexManagedObjectWaitList>::raw(&raw mut wait_list),
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            expected_value,
            loaded_control_value,
            __Cr_optional_15d95::<*mut rt::c_void>::__Cr_new_192e9(),
        )
        .internal_op_deref_const_1a7e3()
    }

    pub unsafe fn Wait_i32(
        isolate: *mut Isolate,
        mode: FutexEmulation_WaitMode,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        rel_timeout_ms: f64,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let mut use_timeout = rel_timeout_ms != f64::INFINITY;
        let mut rel_timeout_ns: isize = -1;
        if use_timeout {
            // Convert to nanoseconds.
            let timeout_ns = rel_timeout_ms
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
        if mode == Self::kSync {
            return Self::WaitSync_i32(
                isolate,
                FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.internal_op_deref_const_6bcd5(), addr),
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
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        rel_timeout_ms: f64,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let mut use_timeout = rel_timeout_ms != f64::INFINITY;
        let mut rel_timeout_ns: isize = -1;
        if use_timeout {
            // Convert to nanoseconds.
            let timeout_ns = rel_timeout_ms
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
        if mode == Self::kSync {
            return Self::WaitSync_isize(
                isolate,
                FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.internal_op_deref_const_6bcd5(), addr),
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
        let _state = rt::scoped(VMState::<7>::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let wait_list = GetWaitList();
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            timeout_time = current_time.base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
        }
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let p = wait_location as *mut atomic_i32;
        let loaded_value = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*p).base.base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexWaitList_i32(
            isolate,
            wait_list,
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            __Cr_optional_15d95::<*mut rt::c_void>::__Cr_new_T_389_124fd(wait_location),
        )
        .internal_op_deref_const_1a7e3()
    }

    pub unsafe fn WaitSync_isize(
        isolate: *mut Isolate,
        wait_location: *mut rt::c_void,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let _state = rt::scoped(VMState::<7>::new(isolate));
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let wait_list = GetWaitList();
        let node = Isolate::futex_wait_list_node(isolate);
        if FutexWaitListNode::IsInSyncWait(node) {
            return Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAtomicsOperationNotAllowed,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Atomics.wait".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
            timeout_time = current_time.base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
        }
        let mut lock_guard = NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list));
        let _lock_guard = rt::guard(&raw mut lock_guard);
        let p = wait_location as *mut atomic_isize;
        let loaded_value = <__Cr___atomic_base_65f19<isize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*p).base.base,
            memory_order_seq_cst,
        );
        Self::WaitSyncImpl_FutexWaitList_isize(
            isolate,
            wait_list,
            node,
            &raw mut lock_guard,
            use_timeout,
            timeout_time,
            value,
            loaded_value,
            __Cr_optional_15d95::<*mut rt::c_void>::__Cr_new_T_389_124fd(wait_location),
        )
        .internal_op_deref_const_1a7e3()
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
        mut wait_location: __Cr_optional_15d95<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kNotEqualValue), isolate));
        }
        if wait_location.__Cr_to_bool_const_b2e93() {
            (*node).wait_location_ =
                *__Cr_optional_15d95::<*mut rt::c_void>::__Cr_op_deref_67575(&raw mut wait_location);
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, true);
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
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result =
                        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kTimedOut), isolate));
                    break;
                }
                let time_until_timeout = timeout_time.base.op_sub_TimeTicks(current_time);
                ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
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
        mut wait_location: __Cr_optional_15d95<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kNotEqualValue), isolate));
        }
        if wait_location.__Cr_to_bool_const_b2e93() {
            (*node).wait_location_ =
                *__Cr_optional_15d95::<*mut rt::c_void>::__Cr_op_deref_67575(&raw mut wait_location);
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, true);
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
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result =
                        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kTimedOut), isolate));
                    break;
                }
                let time_until_timeout = timeout_time.base.op_sub_TimeTicks(current_time);
                ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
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
        mut wait_location: __Cr_optional_15d95<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value.base.op_ne::<1>(value.base) {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kNotEqualValue), isolate));
        }
        if wait_location.__Cr_to_bool_const_b2e93() {
            (*node).wait_location_ =
                *__Cr_optional_15d95::<*mut rt::c_void>::__Cr_op_deref_67575(&raw mut wait_location);
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, true);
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
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result =
                        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kTimedOut), isolate));
                    break;
                }
                let time_until_timeout = timeout_time.base.op_sub_TimeTicks(current_time);
                ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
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
        mut wait_location: __Cr_optional_15d95<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kNotEqualValue), isolate));
        }
        if wait_location.__Cr_to_bool_const_b2e93() {
            (*node).wait_location_ =
                *__Cr_optional_15d95::<*mut rt::c_void>::__Cr_op_deref_67575(&raw mut wait_location);
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, true);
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
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result =
                        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kTimedOut), isolate));
                    break;
                }
                let time_until_timeout = timeout_time.base.op_sub_TimeTicks(current_time);
                ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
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
        mut wait_location: __Cr_optional_15d95<*mut rt::c_void>,
    ) -> DirectHandle<Object> {
        let mut result = DirectHandle::<Object>::new();
        if loaded_value != value {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kNotEqualValue), isolate));
        }
        if wait_location.__Cr_to_bool_const_b2e93() {
            (*node).wait_location_ =
                *__Cr_optional_15d95::<*mut rt::c_void>::__Cr_op_deref_67575(&raw mut wait_location);
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, true);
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
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                // We were woken via Wake.
                result = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kOk), isolate));
                break;
            }
            // No interrupts, now wait.
            if use_timeout {
                let current_time = TimeTicks::Now();
                if op_ge_strong_ordering(
                    current_time.base.op_cmp(timeout_time.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    result =
                        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(kTimedOut), isolate));
                    break;
                }
                let time_until_timeout = timeout_time.base.op_sub_TimeTicks(current_time);
                ConditionVariable::WaitFor(
                    &raw mut (*node).cond_,
                    FutexWaitList::mutex(GetWaitList()),
                    &raw const time_until_timeout,
                );
            } else {
                ConditionVariable::Wait(&raw mut (*node).cond_, FutexWaitList::mutex(GetWaitList()));
            }
            // Spurious wakeup, interrupt or timeout.
        }
        <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
        FutexWaitList::RemoveNode(wait_list, node);
        result
    }
}

pub unsafe fn GetWeakGlobal<T: Copy>(ret: *mut Global<T>, isolate: *mut Isolate, object: Local<T>) {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    *ret = Global::<T>::new_Isolate_ptr_T_367(v8_isolate, object);
    let _global = rt::guard(ret);
    PersistentBase::<T>::SetWeak(ret as *mut PersistentBase<T>);
    core::mem::forget(_global);
}

impl FutexWaitListNode {
    /// Create an async FutexWaitListNode.
    pub unsafe fn ctor_weak_ptr_BackingStore(
        this: *mut Self,
        mut backing_store: weak_ptr<BackingStore>,
        wait_location: *mut rt::c_void,
        promise: DirectHandle<JSPromise>,
        isolate: *mut Isolate,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        ConditionVariable::ctor(&raw mut (*this).cond_);
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).wait_location_ = wait_location;
        (*this).waiting_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(true);
        (*this).interrupted_ = false;
        (*this).in_sync_wait_ = false;
        (*this).async_state_ = {
            rt::temp!(t_8, shared_ptr<TaskRunner>);
            rt::temp!(t_4, Global<Promise>);
            rt::temp!(t_6, Global<Context>);
            *t_8.p() = Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
            );
            let a_2 = t_8.live();
            GetWeakGlobal::<Promise>(t_4.p(), isolate, Utils::ToLocal_DirectHandle_JSPromise(promise));
            let a_5 = t_4.live();
            GetWeakGlobal::<Context>(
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
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: i32,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            factory,
            DirectHandle::<Object>::new(),
        ));
        let wait_location =
            FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.internal_op_deref_const_6bcd5(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        let mut backing_store = weak_ptr::<BackingStore>::new_T_1172(
            rt::scoped(JSArrayBuffer::GetBackingStore(
                array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        let wait_list = GetWaitList();
        let result_kind: FutexEmulation_WaitAsync_ResultKind;
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut atomic_i32;
            let loaded_value = <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*p).base.base,
                memory_order_seq_cst,
            );
            if loaded_value != value {
                result_kind = futex_emulation_wait_async_result_kind::kNotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = futex_emulation_wait_async_result_kind::kTimedOut;
            } else {
                result_kind = futex_emulation_wait_async_result_kind::kAsync;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::ctor_weak_ptr_BackingStore(
                    node,
                    weak_ptr::<BackingStore>::__Cr_new_T_c68df(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state_.op_arrow()).timeout_time =
                        TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
                    let mut task = make_unique_AsyncWaiterTimeoutTask_0(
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
            // Leaving the block collapses the following steps:
            // 18.a. Perform LeaveCriticalSection(WL).
            // 19.b. Perform LeaveCriticalSection(WL).
            // 24. Perform LeaveCriticalSection(WL).
        }
        match result_kind {
            futex_emulation_wait_async_result_kind::kNotEqual => {
                // 18. If v is not equal to w, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "not-equal").
                //   e. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_not_equal_string_30f45(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_result_kind::kTimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_timed_out_string_cb737(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_result_kind::kAsync => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context =
                    DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
                let mut promises = DirectHandle::<OrderedHashSet>::internal_new_T_Isolate_ptr_439a9(
                    crate::src::objects::contexts::Context::atomics_waitasync_promises(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const crate::src::objects::contexts::Context,
                    ),
                    isolate,
                );
                promises = OrderedHashSet::Add_DirectHandle(
                    isolate,
                    promises,
                    DirectHandle::<Object>::new_T_669::<JSPromise>(promise_capability),
                )
                .ToHandleChecked();
                crate::src::objects::contexts::Context::set_atomics_waitasync_promises(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut crate::src::objects::contexts::Context,
                    promises.internal_op_deref_const_6bcd5(),
                );
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<JSPromise>(promise_capability), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
            _ => {}
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
    }

    pub unsafe fn WaitAsync_isize(
        isolate: *mut Isolate,
        array_buffer: DirectHandle<JSArrayBuffer>,
        addr: usize,
        value: isize,
        use_timeout: bool,
        rel_timeout_ns: isize,
        call_type: FutexEmulation_CallType,
    ) -> Tagged_Object {
        let rel_timeout = TimeDelta::FromNanoseconds(rel_timeout_ns);
        let factory = Isolate::factory(isolate);
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let promise_capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            factory,
            DirectHandle::<Object>::new(),
        ));
        let wait_location =
            FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer.internal_op_deref_const_6bcd5(), addr);
        // Get a weak pointer to the backing store, to be stored in the async state of
        // the node.
        let mut backing_store = weak_ptr::<BackingStore>::new_T_1172(
            rt::scoped(JSArrayBuffer::GetBackingStore(
                array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        let wait_list = GetWaitList();
        let result_kind: FutexEmulation_WaitAsync_ResultKind;
        {
            // 16. Perform EnterCriticalSection(WL).
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            // 17. Let w be ! AtomicLoad(typedArray, i).
            let p = wait_location as *mut atomic_isize;
            let loaded_value = <__Cr___atomic_base_65f19<isize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*p).base.base,
                memory_order_seq_cst,
            );
            if loaded_value != value {
                result_kind = futex_emulation_wait_async_result_kind::kNotEqual;
            } else if use_timeout && rel_timeout_ns == 0 {
                result_kind = futex_emulation_wait_async_result_kind::kTimedOut;
            } else {
                result_kind = futex_emulation_wait_async_result_kind::kAsync;
                let node = rt::operator_new(size_of::<FutexWaitListNode>()) as *mut FutexWaitListNode;
                FutexWaitListNode::ctor_weak_ptr_BackingStore(
                    node,
                    weak_ptr::<BackingStore>::__Cr_new_T_c68df(&raw mut backing_store),
                    wait_location,
                    promise_capability,
                    isolate,
                );
                if use_timeout {
                    (*(*node).async_state_.op_arrow()).timeout_time =
                        TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(rel_timeout);
                    let mut task = make_unique_AsyncWaiterTimeoutTask_0(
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
            // Leaving the block collapses the following steps:
            // 18.a. Perform LeaveCriticalSection(WL).
            // 19.b. Perform LeaveCriticalSection(WL).
            // 24. Perform LeaveCriticalSection(WL).
        }
        match result_kind {
            futex_emulation_wait_async_result_kind::kNotEqual => {
                // 18. If v is not equal to w, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "not-equal").
                //   e. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_not_equal_string_30f45(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->not_equal_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_result_kind::kTimedOut => {
                // 19. If t is 0 and mode is async, then
                //   ...
                //   c. Perform ! CreateDataPropertyOrThrow(resultObject, "async", false).
                //   d. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                //     "timed-out").
                //   e. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->false_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_timed_out_string_cb737(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->value_string(), factory->timed_out_string(), Just(kDontThrow)) .FromJust()");
            }
            futex_emulation_wait_async_result_kind::kAsync => {
                // Add the Promise into the NativeContext's atomics_waitasync_promises
                // set, so that the list keeps it alive.
                let native_context =
                    DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
                let mut promises = DirectHandle::<OrderedHashSet>::internal_new_T_Isolate_ptr_439a9(
                    crate::src::objects::contexts::Context::atomics_waitasync_promises(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const crate::src::objects::contexts::Context,
                    ),
                    isolate,
                );
                promises = OrderedHashSet::Add_DirectHandle(
                    isolate,
                    promises,
                    DirectHandle::<Object>::new_T_669::<JSPromise>(promise_capability),
                )
                .ToHandleChecked();
                crate::src::objects::contexts::Context::set_atomics_waitasync_promises(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut crate::src::objects::contexts::Context,
                    promises.internal_op_deref_const_6bcd5(),
                );
                // 26. Perform ! CreateDataPropertyOrThrow(resultObject, "async", true).
                // 27. Perform ! CreateDataPropertyOrThrow(resultObject, "value",
                // promiseCapability.[[Promise]]).
                // 28. Return resultObject.
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_async_string_c34ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, result, factory->async_string(), factory->true_value(), Just(kDontThrow)) .FromJust()");
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(result), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<JSPromise>(promise_capability), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, result, factory->value_string(), promise_capability, Just(kDontThrow)) .FromJust()");
            }
            _ => {}
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
    }
}

pub type FutexEmulation_WaitAsync_ResultKind = i32;
pub mod futex_emulation_wait_async_result_kind {
    pub const kNotEqual: i32 = 0;
    pub const kTimedOut: i32 = 1;
    pub const kAsync: i32 = 2;
}

impl FutexEmulation {
    pub unsafe fn Wake_Tagged_JSArrayBuffer(
        array_buffer: internal_Tagged_c3d49<JSArrayBuffer>,
        addr: usize,
        num_waiters_to_wake: u32,
    ) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        Self::Wake_void_ptr(wait_location, num_waiters_to_wake)
    }

    /// Variant 2: Pass raw |addr| (used for WebAssembly atomic.notify).
    pub unsafe fn Wake_void_ptr(wait_location: *mut rt::c_void, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let location_lists = &raw mut (*wait_list).location_lists_;
        let it = SmallMap_e939::find(location_lists, &raw const wait_location);
        if SmallMap_e939_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_e939::base_end_fbda3(location_lists),
        ) {
            return num_waiters_woken;
        }
        let mut node = (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.head;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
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
            let matching_backing_store =
                !FutexWaitListNode::IsAsync(node) || !(*(*node).async_state_.op_arrow()).backing_store.expired();
            if matching_backing_store {
                <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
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
            // Retrieve the next node to iterate before calling NotifyAsyncWaiter, since
            // NotifyAsyncWaiter takes the node out of this list and re-links it onto
            // another one, clobbering node->next_.
            let next_node = (*node).next_;
            if (*(*node).async_state_.op_arrow()).timeout_time.base.IsNull() {
                // Backing store has been deleted and the node is still waiting, and
                // there's no timeout. It's never going to be woken up, so we can clean it
                // up now. We don't need to cancel the timeout task, because there is
                // none.

                // This cleanup code is not very efficient, since it only kicks in when
                // a new BackingStore has been created in the same memory area where the
                // deleted BackingStore was.
                (*(*node).async_state_.op_arrow()).waiting_for_main_thread_cleanup = true;
                <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
                // This will schedule a task to call ResolveAsyncWaiterPromises, which
                // will then delete the node.
                Self::NotifyAsyncWaiter(node);
            }
            node = next_node;
        }
        num_waiters_woken
    }

    /// Variant 3: Pass a waitqueue (used for WebAssembly waitqueue.notify).
    pub unsafe fn Wake(raw_waitqueue: usize, mut num_waiters_to_wake: u32) -> i32 {
        let mut num_waiters_woken: i32 = 0;
        let managed = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Managed<FutexManagedObjectWaitList>>(
            Tagged_Object::new_usize(raw_waitqueue),
            SourceLocation::CurrentIfDebug(),
        );
        let mut wait_list =
            Managed::<FutexManagedObjectWaitList>::ptr::<{ kWasmFutexManagedObjectWaitListTag }>(managed.op_arrow());
        let _wait_list = rt::guard(&raw mut wait_list);
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(GetWaitList())));
        let mut node = (*Managed_Ptr::<FutexManagedObjectWaitList>::op_arrow(&raw mut wait_list)).head_;
        while !node.is_null() && num_waiters_to_wake > 0 {
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
                node = (*node).next_;
                continue;
            }
            <__Cr_atomic_d82f7<bool>>::op_assign(&raw mut (*node).waiting_, false);
            // WaitSyncImpl will remove the node from the list.
            ConditionVariable::NotifyOne(&raw mut (*node).cond_);
            node = (*node).next_;
            if num_waiters_to_wake != Self::kWakeAll {
                num_waiters_to_wake -= 1;
            }
            num_waiters_woken = num_waiters_woken.wrapping_add(1);
        }
        num_waiters_woken
    }

    /// Remove the node's Promise from the NativeContext's Promise set.
    pub unsafe fn CleanupAsyncWaiterPromise(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate. This function
        // may allocate memory. To avoid deadlocks, we shouldn't be holding the
        // FutexEmulationGlobalState::mutex.

        let isolate = (*(*node).async_state_.op_arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        if !(*(*node).async_state_.op_arrow()).promise.base.base.IsEmpty() {
            let promise = internal_Cast_T_SourceLocation_520_cef79::<JSPromise, JSPromise>(
                Utils::OpenDirectHandle_Promise_ptr(
                    Local::<Promise>::op_deref(&PersistentBase::<Promise>::Get(
                        &raw const (*(*node).async_state_.op_arrow()).promise.base,
                        v8_isolate,
                    )),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            // Promise keeps the NativeContext alive.
            let native_context = internal_Cast_T_SourceLocation_520_cef79::<NativeContext, NativeContext>(
                Utils::OpenDirectHandle_Context_ptr(
                    Local::<Context>::op_deref(&PersistentBase::<Context>::Get(
                        &raw const (*(*node).async_state_.op_arrow()).native_context.base,
                        v8_isolate,
                    )),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            // Remove the Promise from the NativeContext's set.
            let mut promises = DirectHandle::<OrderedHashSet>::internal_new_T_Isolate_ptr_439a9(
                crate::src::objects::contexts::Context::atomics_waitasync_promises(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const crate::src::objects::contexts::Context,
                ),
                isolate,
            );
            OrderedHashTable::<OrderedHashSet, 1>::Delete_Tagged_OrderedHashSet(
                isolate,
                promises.internal_op_deref_const_6bcd5(),
                Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base),
            );
            promises = OrderedHashTable::<OrderedHashSet, 1>::Shrink_DirectHandle_DirectHandle_OrderedHashSet(
                isolate, promises,
            );
            crate::src::objects::contexts::Context::set_atomics_waitasync_promises(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut crate::src::objects::contexts::Context,
                promises.internal_op_deref_const_6bcd5(),
            );
        } else {
            // NativeContext keeps the Promise alive; if the Promise is dead then
            // surely NativeContext is too.
        }
    }

    pub unsafe fn ResolveAsyncWaiterPromise(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate.

        let isolate = (*(*node).async_state_.op_arrow()).isolate_for_async_waiters;
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        // Try to cancel the timeout task (if one exists). If the timeout task exists,
        // cancelling it will always succeed. It's not possible for the timeout task
        // to be running, since it's scheduled to run in the same thread as this task.

        // Using the CancelableTaskManager here is OK since the Isolate is guaranteed
        // to be alive - FutexEmulation::IsolateDeinit removes all FutexWaitListNodes
        // owned by an Isolate which is going to die.
        FutexWaitListNode::CancelTimeoutTask(node);
        if (*(*node).async_state_.op_arrow()).waiting_for_main_thread_cleanup {
            // The node was determined to be unnecessary by Wake (e.g. because the
            // context died or backing store was deleted). Thus no further action is
            // necessary, we shouldn't resolve the promise.
            return;
        }
        if !(*(*node).async_state_.op_arrow()).promise.base.base.IsEmpty() {
            let native_context = PersistentBase::<Context>::Get(
                &raw const (*(*node).async_state_.op_arrow()).native_context.base,
                v8_isolate,
            );
            rt::local!(contextScope, Context_Scope);
            Context_Scope::ctor(contextScope, native_context);
            let _contextScope = rt::guard(contextScope);
            let promise =
                DirectHandle::<JSPromise>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    JSPromise,
                    JSPromise,
                >(
                    Utils::OpenHandle_Promise_ptr(
                        Local::<Promise>::op_deref(&PersistentBase::<Promise>::Get(
                            &raw const (*(*node).async_state_.op_arrow()).promise.base,
                            v8_isolate,
                        )),
                        false,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ));
            // When waiters are notified, their timeout_time is reset. Having a
            // non-zero timeout_time here means the waiter timed out.
            let result_string: DirectHandle<String_> =
                if !(*(*node).async_state_.op_arrow()).timeout_time.base.op_eq(TimeTicks::new().base) {
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_timed_out_string_cb737(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                } else {
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_ok_string_79ff6(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                };
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(JSPromise::Resolve(
                promise,
                DirectHandle::<Object>::new_T_669::<String_>(result_string),
            ));
        }
    }

    /// Resolve the Promises of the async waiters which belong to |isolate|.
    pub unsafe fn ResolveAsyncWaiterPromises(isolate: *mut Isolate) {
        // This function must run in the main thread of isolate.

        let wait_list = GetWaitList();
        let mut node: *mut FutexWaitListNode;
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve_;
            let it = SmallMap_7063::find(isolate_map, &raw const isolate);
            node = (*SmallMap_7063_iterator::base_op_arrow_const_945fd(&raw const it)).second.head;
            SmallMap_7063::base_erase_iterator_ref_04807(isolate_map, &raw const it);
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
            // We've already tried to cancel the timeout task for the node; since we're
            // now in the same thread the timeout task is supposed to run, we know the
            // timeout task will never happen, and it's safe to delete the node here.
            node = FutexWaitList::DeleteAsyncWaiterNode(node);
        }
    }

    pub unsafe fn HandleAsyncWaiterTimeout(node: *mut FutexWaitListNode) {
        // This function must run in the main thread of node's Isolate.
        let wait_list = GetWaitList();
        {
            let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
            (*(*node).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
            if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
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

    /// Called before |isolate| dies. Removes async waiters owned by |isolate|.
    pub unsafe fn IsolateDeinit(isolate: *mut Isolate) {
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        // Iterate all locations to find nodes belonging to "isolate" and delete them.
        // The Isolate is going away; don't bother cleaning up the Promises in the
        // NativeContext. Also we don't need to cancel the timeout tasks, since they
        // will be cancelled by Isolate::Deinit.
        let location_lists = &raw mut (*wait_list).location_lists_;
        let mut it = SmallMap_e939::base_begin_cb9fb(location_lists);
        while !SmallMap_e939_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_e939::base_end_fbda3(location_lists),
        ) {
            let head = &raw mut (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.head;
            let tail = &raw mut (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.tail;
            FutexWaitList::DeleteNodesForIsolate(isolate, head, tail);
            // head and tail are either both nullptr or both non-nullptr.
            if (*head).is_null() {
                it = SmallMap_e939::base_erase_iterator_ref_04807(location_lists, &raw const it);
            } else {
                SmallMap_e939_iterator::base_op_inc_20aad(&raw mut it);
            }
        }
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let mut it = SmallMap_7063::find(isolate_map, &raw const isolate);
        if !SmallMap_7063_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_7063::base_end_fbda3(isolate_map),
        ) {
            let mut node = (*SmallMap_7063_iterator::base_op_arrow_const_945fd(&raw const it)).second.head;
            while !node.is_null() {
                (*(*node).async_state_.op_arrow()).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
                node = FutexWaitList::DeleteAsyncWaiterNode(node);
            }
            SmallMap_7063::base_erase_iterator_ref_04807(isolate_map, &raw const it);
        }
        FutexWaitList::Verify(wait_list);
    }

    /// Return the number of threads or async waiters waiting on |addr|. Should
    /// only be used for testing.
    pub unsafe fn NumWaitersForTesting(array_buffer: internal_Tagged_c3d49<JSArrayBuffer>, addr: usize) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let location_lists = &raw mut (*wait_list).location_lists_;
        let it = SmallMap_e939::find(location_lists, &raw const wait_location);
        if SmallMap_e939_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_e939::base_end_fbda3(location_lists),
        ) {
            return num_waiters;
        }
        let mut node = (*SmallMap_e939_iterator::base_op_arrow_const_945fd(&raw const it)).second.head;
        while !node.is_null() {
            'next: {
                if !<__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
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

    /// Return the number of async waiters which were waiting for |addr| and are
    /// now waiting for the Promises to be resolved. Should only be used for
    /// testing.
    pub unsafe fn NumUnresolvedAsyncPromisesForTesting(
        array_buffer: internal_Tagged_c3d49<JSArrayBuffer>,
        addr: usize,
    ) -> i32 {
        let wait_location = FutexWaitList::ToWaitLocation_Tagged_JSArrayBuffer(array_buffer, addr);
        let wait_list = GetWaitList();
        let _lock_guard = rt::scoped(NoGarbageCollectionMutexGuard::new(FutexWaitList::mutex(wait_list)));
        let mut num_waiters: i32 = 0;
        let isolate_map = &raw mut (*wait_list).isolate_promises_to_resolve_;
        let mut begin_1 = SmallMap_7063::base_begin_cb9fb(isolate_map);
        let end_1 = SmallMap_7063::base_end_fbda3(isolate_map);
        while !SmallMap_7063_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            let it = SmallMap_7063_iterator::base_op_deref_const_335bd(&raw const begin_1)
                as *const pair<*mut Isolate, FutexWaitList_HeadAndTail>;
            let mut node = (*it).second.head;
            while !node.is_null() {
                'next: {
                    if <__Cr___atomic_base_65f19<bool>>::to_bool(&raw const (*node).waiting_.base) {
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
            SmallMap_7063_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
        num_waiters
    }
}

impl FutexWaitList {
    /// For checking the internal consistency of the FutexWaitList.
    pub unsafe fn Verify(this: *const Self) {}

    /// Returns true if |node| is on the linked list starting with |head|.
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
    /// prev_ and next_ are protected by `GetWaitList()::mutex()`.
    pub prev_: *mut FutexWaitListNode,
    pub next_: *mut FutexWaitListNode,
    /// The memory location the FutexWaitListNode is waiting on. Equals
    /// backing_store_->buffer_start() + wait_addr at FutexWaitListNode creation
    /// time. This address is used find the node in the per-location list, or to
    /// remove it.
    /// Note that during an async wait the BackingStore might get deleted while
    /// this node is alive.
    pub wait_location_: *mut rt::c_void,
    /// waiting_ is std::atomic<bool> to allow safe relaxed reads outside mutex
    /// locks.
    pub waiting_: __Cr_atomic_d82f7<bool>,
    pub interrupted_: bool,
    /// in_sync_wait_ tracks whether the isolate thread is executing inside a
    /// WaitSync scope. Modified exclusively by the isolate thread itself.
    pub in_sync_wait_: bool,
    /// State used for an async wait; nullptr on sync waits.
    pub async_state_: unique_ptr_AsyncState,
}

impl FutexWaitListNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AsyncState::__Cr_dtor_079ba(&raw mut (*this).async_state_);
        ConditionVariable::dtor(&raw mut (*this).cond_);
    }

    /// Create a sync FutexWaitListNode.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConditionVariable::ctor(&raw mut (*this).cond_);
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).wait_location_ = std::ptr::null_mut::<rt::c_void>();
        (*this).waiting_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).interrupted_ = false;
        (*this).in_sync_wait_ = false;
        (*this).async_state_ = unique_ptr_AsyncState::new_157();
    }

    #[inline]
    pub unsafe fn IsAsync(this: *const Self) -> bool {
        !op_eq::<FutexWaitListNode_AsyncState, __Cr_default_delete_b7b17<FutexWaitListNode_AsyncState>>(
            (*this).async_state_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn IsInSyncWait(this: *const Self) -> bool { (*this).in_sync_wait_ }

    #[inline]
    pub unsafe fn SetInSyncWait(this: *mut Self, v: bool) { (*this).in_sync_wait_ = v; }
}

/// Async wait requires substantially more information than synchronous wait.
/// Hence store that additional information in a heap-allocated struct to make
/// it more obvious that this will only be needed for the async case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FutexWaitListNode_AsyncState {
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
    /// If timeout_time_ is base::TimeTicks(), this async waiter doesn't have a
    /// timeout or has already been notified. Values other than base::TimeTicks()
    /// are used for async waiters with an active timeout.
    pub timeout_time: TimeTicks,
    /// The task ID of the timeout task.
    pub timeout_task_id: usize,
    /// True if the node is ready to be deleted (has to happen on the main
    /// thread).
    pub waiting_for_main_thread_cleanup: bool,
}

impl FutexWaitListNode_AsyncState {
    #[inline]
    pub unsafe fn ctor(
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
        (*this).task_runner = <shared_ptr<TaskRunner>>::__Cr_new_T_8c1f9(&raw mut task_runner);
        (*this).backing_store = weak_ptr::<BackingStore>::__Cr_new_T_c68df(&raw mut backing_store);
        Global::<Promise>::ctor(&raw mut (*this).promise, promise);
        Global::<Context>::ctor(&raw mut (*this).native_context, native_context);
        (*this).timeout_time = TimeTicks::new();
        (*this).timeout_task_id = CancelableTaskManager::kInvalidTaskId;
        (*this).waiting_for_main_thread_cleanup = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Assert that the timeout task was cancelled.
        Global::<Context>::dtor(&raw mut (*this).native_context);
        Global::<Promise>::dtor(&raw mut (*this).promise);
        weak_ptr::<BackingStore>::dtor(&raw mut (*this).backing_store);
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).task_runner);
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
    /// Pass to Wake() to wake all waiters.
    pub const kWakeAll: u32 = u32::MAX;
}
