// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/v8threads.cc, src/execution/v8threads.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_locker::{Locker, Unlocker};
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_ThreadId_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::atomicops::Relaxed_Store_isize;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::thread_id::ThreadId;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{ExecutionAccess, Isolate_PerIsolateThreadData};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::objects::Relocatable;
use crate::src::objects::visitors::RootVisitor;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};

/// Track whether this V8 instance has ever called v8::Locker. This allows the
/// API code to verify that the lock is always held when V8 is being entered.
pub static g_locker_was_ever_used_: rt::Global<isize> = rt::Global::new(0);

impl Locker {
    /// Once the Locker is initialized, the current thread will be guaranteed to have
    /// the lock for a given isolate.
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate) {
        (*this).has_lock_ = false;
        (*this).top_level_ = true;
        (*this).isolate_ = isolate as *mut crate::src::execution::isolate::Isolate;
        // Record that the Locker has been used at least once.
        Relaxed_Store_isize(g_locker_was_ever_used_.p(), 1);
        crate::src::execution::isolate::Isolate::set_was_locker_ever_used((*this).isolate_);
        // Get the big lock if necessary.
        if !ThreadManager::IsLockedByCurrentThread(crate::src::execution::isolate::Isolate::thread_manager(
            (*this).isolate_,
        )) {
            ThreadManager::Lock(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
            (*this).has_lock_ = true;
            // This may be a locker within an unlocker in which case we have to
            // get the saved state for this thread and restore it.
            if ThreadManager::RestoreThread(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_)) {
                (*this).top_level_ = false;
            }
        }
    }

    /// *
    /// Returns whether or not the locker for a given isolate, is locked by the
    /// current thread.
    pub unsafe fn IsLocked(isolate: *mut Isolate) -> bool {
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        ThreadManager::IsLockedByCurrentThread(crate::src::execution::isolate::Isolate::thread_manager(i_isolate))
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).has_lock_ {
            if (*this).top_level_ {
                ThreadManager::FreeThreadResources(crate::src::execution::isolate::Isolate::thread_manager(
                    (*this).isolate_,
                ));
            } else {
                ThreadManager::ArchiveThread(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
            }
            ThreadManager::Unlock(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
        }
    }
}

impl Unlocker {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate as *mut crate::src::execution::isolate::Isolate;
        ThreadManager::ArchiveThread(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
        ThreadManager::Unlock(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
    }

    pub unsafe fn dtor(this: *mut Self) {
        ThreadManager::Lock(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
        ThreadManager::RestoreThread(crate::src::execution::isolate::Isolate::thread_manager((*this).isolate_));
    }
}

impl ThreadManager {
    pub unsafe fn InitThread(this: *mut Self, lock: *const ExecutionAccess) {
        crate::src::execution::isolate::Isolate::InitializeThreadLocal((*this).isolate_);
        StackGuard::InitThread(crate::src::execution::isolate::Isolate::stack_guard((*this).isolate_), lock);
        Debug::InitThread(crate::src::execution::isolate::Isolate::debug((*this).isolate_), lock);
    }

    pub unsafe fn RestoreThread(this: *mut Self) -> bool {
        // First check whether the current thread has been 'lazily archived', i.e.
        // not archived at all.  If that is the case we put the state storage we
        // had prepared back in the free list, since we didn't need it after all.
        let a_1 = ThreadId::Current();
        if (*this).lazily_archived_thread_.op_eq(a_1) {
            (*this).lazily_archived_thread_ = ThreadId::Invalid();
            let per_thread = crate::src::execution::isolate::Isolate::FindPerThreadDataForThisThread((*this).isolate_);
            ThreadState::set_id((*this).lazily_archived_thread_state_, ThreadId::Invalid());
            ThreadState::LinkInto((*this).lazily_archived_thread_state_, ThreadState::FREE_LIST);
            (*this).lazily_archived_thread_state_ = std::ptr::null_mut::<ThreadState>();
            Isolate_PerIsolateThreadData::set_thread_state(per_thread, std::ptr::null_mut::<ThreadState>());
            return true;
        }
        // Make sure that the preemption thread cannot modify the thread state while
        // it is being archived or restored.
        let mut access = ExecutionAccess::new((*this).isolate_);
        let _access = rt::guard(&raw mut access);
        // If there is another thread that was lazily archived then we have to really
        // archive it now.
        if (*this).lazily_archived_thread_.IsValid() {
            Self::EagerlyArchiveThread(this);
        }
        let per_thread = crate::src::execution::isolate::Isolate::FindPerThreadDataForThisThread((*this).isolate_);
        if per_thread.is_null() || Isolate_PerIsolateThreadData::thread_state(per_thread).is_null() {
            // This is a new thread.
            Self::InitThread(this, &raw const access);
            return false;
        }
        // In case multi-cage pointer compression mode is enabled ensure that
        // current thread's cage base values are properly initialized.
        let state = Isolate_PerIsolateThreadData::thread_state(per_thread);
        let mut from = ThreadState::data(state);
        from = HandleScopeImplementer::RestoreThread(
            crate::src::execution::isolate::Isolate::handle_scope_implementer((*this).isolate_),
            from,
        );
        from = crate::src::execution::isolate::Isolate::RestoreThread((*this).isolate_, from);
        from = Relocatable::RestoreState((*this).isolate_, from);
        // Stack guard should be restored before Debug, etc. since Debug etc. might
        // depend on a correct stack guard.
        from =
            StackGuard::RestoreStackGuard(crate::src::execution::isolate::Isolate::stack_guard((*this).isolate_), from);
        from = Debug::RestoreDebug(crate::src::execution::isolate::Isolate::debug((*this).isolate_), from);
        from = Stack::RestoreStack(crate::src::execution::isolate::Isolate::regexp_stack((*this).isolate_), from);
        from =
            Bootstrapper::RestoreState(crate::src::execution::isolate::Isolate::bootstrapper((*this).isolate_), from);
        Isolate_PerIsolateThreadData::set_thread_state(per_thread, std::ptr::null_mut::<ThreadState>());
        ThreadState::set_id(state, ThreadId::Invalid());
        ThreadState::Unlink(state);
        ThreadState::LinkInto(state, ThreadState::FREE_LIST);
        true
    }

    pub unsafe fn Lock(this: *mut Self) {
        Mutex::Lock(&raw mut (*this).mutex_);
        __atomic_base_ThreadId_0::store(&raw mut (*this).mutex_owner_.base, ThreadId::Current(), memory_order_relaxed);
    }

    pub unsafe fn Unlock(this: *mut Self) {
        __atomic_base_ThreadId_0::store(&raw mut (*this).mutex_owner_.base, ThreadId::Invalid(), memory_order_relaxed);
        Mutex::Unlock(&raw mut (*this).mutex_);
    }
}

pub unsafe fn ArchiveSpacePerThread() -> i32 {
    HandleScopeImplementer::ArchiveSpacePerThread()
        .wrapping_add(crate::src::execution::isolate::Isolate::ArchiveSpacePerThread())
        .wrapping_add(Debug::ArchiveSpacePerThread())
        .wrapping_add(StackGuard::ArchiveSpacePerThread())
        .wrapping_add(Stack::ArchiveSpacePerThread())
        .wrapping_add(Bootstrapper::ArchiveSpacePerThread())
        .wrapping_add(Relocatable::ArchiveSpacePerThread())
}

impl ThreadState {
    pub unsafe fn ctor(this: *mut Self, thread_manager: *mut ThreadManager) {
        (*this).id_ = ThreadId::Invalid();
        (*this).data_ = std::ptr::null_mut::<i8>();
        (*this).next_ = this;
        (*this).previous_ = this;
        (*this).thread_manager_ = thread_manager;
    }

    pub unsafe fn dtor(this: *mut Self) { internal_DeleteArray_T_63_f1433::<i8>((*this).data_); }

    pub unsafe fn AllocateSpace(this: *mut Self) { (*this).data_ = NewArray::<i8>(ArchiveSpacePerThread() as usize); }

    pub unsafe fn Unlink(this: *mut Self) {
        (*(*this).next_).previous_ = (*this).previous_;
        (*(*this).previous_).next_ = (*this).next_;
    }

    pub unsafe fn LinkInto(this: *mut Self, list: ThreadState_List) {
        let flying_anchor: *mut Self = if list == Self::FREE_LIST {
            (*(*this).thread_manager_).free_anchor_
        } else {
            (*(*this).thread_manager_).in_use_anchor_
        };
        (*this).next_ = (*flying_anchor).next_;
        (*this).previous_ = flying_anchor;
        (*flying_anchor).next_ = this;
        (*(*this).next_).previous_ = this;
    }
}

impl ThreadManager {
    pub unsafe fn GetFreeThreadState(this: *mut Self) -> *mut ThreadState {
        let gotten = (*(*this).free_anchor_).next_;
        if gotten == (*this).free_anchor_ {
            let new_thread_state = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
            ThreadState::ctor(new_thread_state, this);
            ThreadState::AllocateSpace(new_thread_state);
            return new_thread_state;
        }
        gotten
    }

    /// Iterate over in-use states.
    /// Gets the first in the list of archived threads.
    pub unsafe fn FirstThreadStateInUse(this: *mut Self) -> *mut ThreadState {
        ThreadState::Next((*this).in_use_anchor_)
    }
}

impl ThreadState {
    /// Returns nullptr after the last one.
    pub unsafe fn Next(this: *mut Self) -> *mut Self {
        if (*this).next_ == (*(*this).thread_manager_).in_use_anchor_ {
            return std::ptr::null_mut::<Self>();
        }
        (*this).next_
    }
}

impl ThreadManager {
    /// Thread ids must start with 1, because in TLS having thread id 0 can't
    /// be distinguished from not having a thread id at all (since NULL is
    /// defined as 0.)
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).mutex_owner_ =
            __Cr_atomic_d82f7::<ThreadId, __atomic_base_ThreadId_0>::__Cr_new_T_e4ee5(ThreadId::Invalid());
        (*this).lazily_archived_thread_ = ThreadId::Invalid();
        (*this).lazily_archived_thread_state_ = std::ptr::null_mut::<ThreadState>();
        (*this).free_anchor_ = std::ptr::null_mut::<ThreadState>();
        (*this).in_use_anchor_ = std::ptr::null_mut::<ThreadState>();
        (*this).isolate_ = isolate;
        let p_1 = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
        ThreadState::ctor(p_1, this);
        (*this).free_anchor_ = p_1;
        let p_2 = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
        ThreadState::ctor(p_2, this);
        (*this).in_use_anchor_ = p_2;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::DeleteThreadStateList(this, (*this).free_anchor_);
        Self::DeleteThreadStateList(this, (*this).in_use_anchor_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn DeleteThreadStateList(this: *mut Self, anchor: *mut ThreadState) {
        // The list starts and ends with the anchor.
        let mut current = (*anchor).next_;
        while current != anchor {
            let next = (*current).next_;
            if !current.is_null() {
                ThreadState::dtor(current);
                rt::operator_delete(current as *mut rt::c_void);
            }
            current = next;
        }
        if !anchor.is_null() {
            ThreadState::dtor(anchor);
            rt::operator_delete(anchor as *mut rt::c_void);
        }
    }

    pub unsafe fn ArchiveThread(this: *mut Self) {
        let state = Self::GetFreeThreadState(this);
        ThreadState::Unlink(state);
        let per_thread =
            crate::src::execution::isolate::Isolate::FindOrAllocatePerThreadDataForThisThread((*this).isolate_);
        Isolate_PerIsolateThreadData::set_thread_state(per_thread, state);
        (*this).lazily_archived_thread_ = ThreadId::Current();
        (*this).lazily_archived_thread_state_ = state;
        ThreadState::set_id(state, Self::CurrentId(this));
    }

    pub unsafe fn EagerlyArchiveThread(this: *mut Self) {
        let state = (*this).lazily_archived_thread_state_;
        ThreadState::LinkInto(state, ThreadState::IN_USE_LIST);
        let mut to = ThreadState::data(state);
        // Ensure that data containing GC roots are archived first, and handle them
        // in ThreadManager::Iterate(RootVisitor*).
        to = HandleScopeImplementer::ArchiveThread(
            crate::src::execution::isolate::Isolate::handle_scope_implementer((*this).isolate_),
            to,
        );
        to = crate::src::execution::isolate::Isolate::ArchiveThread((*this).isolate_, to);
        to = Relocatable::ArchiveState((*this).isolate_, to);
        to = StackGuard::ArchiveStackGuard(crate::src::execution::isolate::Isolate::stack_guard((*this).isolate_), to);
        to = Debug::ArchiveDebug(crate::src::execution::isolate::Isolate::debug((*this).isolate_), to);
        to = Stack::ArchiveStack(crate::src::execution::isolate::Isolate::regexp_stack((*this).isolate_), to);
        to = Bootstrapper::ArchiveState(crate::src::execution::isolate::Isolate::bootstrapper((*this).isolate_), to);
        (*this).lazily_archived_thread_ = ThreadId::Invalid();
        (*this).lazily_archived_thread_state_ = std::ptr::null_mut::<ThreadState>();
    }

    pub unsafe fn FreeThreadResources(this: *mut Self) {
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        HandleScopeImplementer::FreeThreadResources(crate::src::execution::isolate::Isolate::handle_scope_implementer(
            (*this).isolate_,
        ));
        crate::src::execution::isolate::Isolate::FreeThreadResources((*this).isolate_);
        StackGuard::FreeThreadResources(crate::src::execution::isolate::Isolate::stack_guard((*this).isolate_));
        Stack::FreeThreadResources(crate::src::execution::isolate::Isolate::regexp_stack((*this).isolate_));
        Bootstrapper::FreeThreadResources(crate::src::execution::isolate::Isolate::bootstrapper((*this).isolate_));
    }

    pub unsafe fn IsArchived(this: *mut Self) -> bool {
        let data = crate::src::execution::isolate::Isolate::FindPerThreadDataForThisThread((*this).isolate_);
        !data.is_null() && !Isolate_PerIsolateThreadData::thread_state(data).is_null()
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        // Expecting no threads during serialization/deserialization
        let mut state = Self::FirstThreadStateInUse(this);
        while !state.is_null() {
            let mut data = ThreadState::data(state);
            data = HandleScopeImplementer::Iterate_i8_ptr(v, data);
            data = crate::src::execution::isolate::Isolate::Iterate_i8_ptr((*this).isolate_, v, data);
            data = Relocatable::Iterate(v, data);
            data = StackGuard::Iterate(v, data);
            data = Debug::Iterate_i8_ptr(v, data);
            state = ThreadState::Next(state);
        }
    }

    pub unsafe fn IterateArchivedThreads(this: *mut Self, v: *mut ThreadVisitor) {
        let mut state = Self::FirstThreadStateInUse(this);
        while !state.is_null() {
            let mut data = ThreadState::data(state);
            data = data.offset(HandleScopeImplementer::ArchiveSpacePerThread() as isize);
            crate::src::execution::isolate::Isolate::IterateThread((*this).isolate_, v, data);
            state = ThreadState::Next(state);
        }
    }

    pub unsafe fn CurrentId(this: *mut Self) -> ThreadId { ThreadId::Current() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadState {
    pub id_: ThreadId,
    pub data_: *mut i8,
    pub next_: *mut ThreadState,
    pub previous_: *mut ThreadState,
    pub thread_manager_: *mut ThreadManager,
}

pub type ThreadState_List = u32;
impl ThreadState {
    pub const FREE_LIST: ThreadState_List = 0;
    pub const IN_USE_LIST: ThreadState_List = 1;

    /// Id of thread.
    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: ThreadId) { (*this).id_ = id; }

    /// Get data area for archiving a thread.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVisitor_vtable {
    pub VisitThread: unsafe fn(*mut ThreadVisitor, *mut crate::src::execution::isolate::Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut ThreadVisitor),
    pub delete: unsafe fn(*mut ThreadVisitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVisitor {
    pub vptr: *const rt::Table,
}

pub static ThreadVisitor_VTABLE: rt::Const<(rt::VTable<ThreadVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadVisitor_vtable {
        VisitThread: |p0, p1, p2| rt::pure_virtual(),
        destroy: ThreadVisitor::dtor,
        delete: |p0| unsafe {
            ThreadVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ThreadVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ThreadVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub mutex_: Mutex,
    pub mutex_owner_: __Cr_atomic_d82f7<ThreadId, __atomic_base_ThreadId_0>,
    pub lazily_archived_thread_: ThreadId,
    pub lazily_archived_thread_state_: *mut ThreadState,
    /// In the following two lists there is always at least one object on the list.
    /// The first object is a flying anchor that is only there to simplify linking
    /// and unlinking.
    /// Head of linked list of free states.
    pub free_anchor_: *mut ThreadState,
    /// Head of linked list of states in use.
    pub in_use_anchor_: *mut ThreadState,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn IsLockedByCurrentThread(this: *const Self) -> bool {
        __atomic_base_ThreadId_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).mutex_owner_.base,
            memory_order_relaxed,
        )
        .op_eq(ThreadId::Current())
    }

    #[inline]
    pub unsafe fn IsLockedByThread(this: *const Self, id: ThreadId) -> bool {
        __atomic_base_ThreadId_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).mutex_owner_.base,
            memory_order_relaxed,
        )
        .op_eq(id)
    }
}
