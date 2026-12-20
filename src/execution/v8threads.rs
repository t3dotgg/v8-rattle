// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/v8threads.cc, src/execution/v8threads.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_maybe::Dtor;
use crate::lib::atomic::{AtomicThreadId, MEMORY_ORDER_RELAXED, __atomic_base};
use crate::src::base::atomicops::relaxed_store_isize;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::thread_id::ThreadId;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{ExecutionAccess, Isolate, PerIsolateThreadData};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::objects::Relocatable;
use crate::src::objects::visitors::RootVisitor;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::utils::allocation::{delete_array, new_array};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadState {
    pub id: ThreadId,
    pub data: *mut i8,
    pub next: *mut ThreadState,
    pub previous: *mut ThreadState,
    pub thread_manager: *mut ThreadManager,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThreadStateList {
    FREE_LIST,
    IN_USE_LIST,
}

impl ThreadState {
    /// Id of thread.
    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: ThreadId) { (*this).id = id; }

    /// Get data area for archiving a thread.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVisitor {
    pub vptr: *const rt::Table,
}

impl ThreadVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(THREAD_VISITOR_VTABLE) } }

    /// ThreadLocalTop may be only available during this call.
    #[inline(always)]
    pub unsafe fn visit_thread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        ((**(this as *const *const ThreadVisitorVtable)).visit_thread)(this, isolate, top)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVisitorVtable {
    pub visit_thread: unsafe fn(*mut ThreadVisitor, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut ThreadVisitor),
    pub delete: unsafe fn(*mut ThreadVisitor),
}

pub static THREAD_VISITOR_VTABLE: rt::Const<(rt::VTable<ThreadVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadVisitorVtable {
        visit_thread: |p0, p1, p2| rt::pure_virtual(),
        destroy: ThreadVisitor::destroy,
        delete: |p0| unsafe {
            ThreadVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub mutex: Mutex,
    pub mutex_owner: AtomicThreadId,
    pub lazily_archived_thread: ThreadId,
    pub lazily_archived_thread_state: *mut ThreadState,
    /// In the following two lists there is always at least one object on the list.
    /// The first object is a flying anchor that is only there to simplify linking
    /// and unlinking.
    /// Head of linked list of free states.
    pub free_anchor: *mut ThreadState,
    /// Head of linked list of states in use.
    pub in_use_anchor: *mut ThreadState,
    pub isolate: *mut Isolate,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn is_locked_by_current_thread(this: *const Self) -> bool {
        __atomic_base::load(&raw const (*this).mutex_owner.base, MEMORY_ORDER_RELAXED).eq(ThreadId::current())
    }

    #[inline]
    pub unsafe fn is_locked_by_thread(this: *const Self, id: ThreadId) -> bool {
        __atomic_base::load(&raw const (*this).mutex_owner.base, MEMORY_ORDER_RELAXED).eq(id)
    }
}

/// Track whether this V8 instance has ever called v8::Locker. This allows the
/// API code to verify that the lock is always held when V8 is being entered.
pub static G_LOCKER_WAS_EVER_USED: rt::Global<isize> = rt::Global::new(0);

impl Locker {
    /// Once the Locker is initialized, the current thread will be guaranteed to have
    /// the lock for a given isolate.
    pub unsafe fn initialize(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        rt::dcheck!(!isolate.is_null());
        (*this).has_lock = false;
        (*this).top_level = true;
        (*this).isolate = isolate as *mut Isolate;
        // Record that the Locker has been used at least once.
        relaxed_store_isize(G_LOCKER_WAS_EVER_USED.p(), 1);
        Isolate::set_was_locker_ever_used((*this).isolate);
        // Get the big lock if necessary.
        if !ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate)) {
            ThreadManager::lock(Isolate::thread_manager((*this).isolate));
            (*this).has_lock = true;
            // This may be a locker within an unlocker in which case we have to
            // get the saved state for this thread and restore it.
            if ThreadManager::restore_thread(Isolate::thread_manager((*this).isolate)) {
                (*this).top_level = false;
            }
        }
        rt::dcheck!(ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate)));
    }

    /// Returns whether or not the locker for a given isolate, is locked by the
    /// current thread.
    pub unsafe fn is_locked(isolate: *mut v8_isolate::Isolate) -> bool {
        rt::dcheck!(!isolate.is_null());
        let i_isolate = isolate as *mut Isolate;
        ThreadManager::is_locked_by_current_thread(Isolate::thread_manager(i_isolate))
    }

    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate)));
        if (*this).has_lock {
            if (*this).top_level {
                ThreadManager::free_thread_resources(Isolate::thread_manager((*this).isolate));
            } else {
                ThreadManager::archive_thread(Isolate::thread_manager((*this).isolate));
            }
            ThreadManager::unlock(Isolate::thread_manager((*this).isolate));
        }
    }
}

rt::forward!(Locker as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl Unlocker {
    pub unsafe fn initialize(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        rt::dcheck!(!isolate.is_null());
        (*this).isolate = isolate as *mut Isolate;
        rt::dcheck!(ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate)));
        ThreadManager::archive_thread(Isolate::thread_manager((*this).isolate));
        ThreadManager::unlock(Isolate::thread_manager((*this).isolate));
    }

    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(!ThreadManager::is_locked_by_current_thread(Isolate::thread_manager((*this).isolate)));
        ThreadManager::lock(Isolate::thread_manager((*this).isolate));
        ThreadManager::restore_thread(Isolate::thread_manager((*this).isolate));
    }
}

impl ThreadManager {
    pub unsafe fn init_thread(this: *mut Self, lock: *const ExecutionAccess) {
        Isolate::initialize_thread_local((*this).isolate);
        StackGuard::init_thread(Isolate::stack_guard((*this).isolate), lock);
        Debug::init_thread(Isolate::debug((*this).isolate), lock);
    }

    pub unsafe fn restore_thread(this: *mut Self) -> bool {
        rt::dcheck!(Self::is_locked_by_current_thread(this));
        // First check whether the current thread has been 'lazily archived', i.e.
        // not archived at all.  If that is the case we put the state storage we
        // had prepared back in the free list, since we didn't need it after all.
        let a = ThreadId::current();
        if (*this).lazily_archived_thread.eq(a) {
            (*this).lazily_archived_thread = ThreadId::invalid();
            let per_thread = Isolate::find_per_thread_data_for_this_thread((*this).isolate);
            rt::dcheck!(!per_thread.is_null());
            rt::dcheck!(PerIsolateThreadData::thread_state(per_thread) == (*this).lazily_archived_thread_state);
            ThreadState::set_id((*this).lazily_archived_thread_state, ThreadId::invalid());
            ThreadState::link_into((*this).lazily_archived_thread_state, ThreadStateList::FREE_LIST);
            (*this).lazily_archived_thread_state = ptr::null_mut();
            PerIsolateThreadData::set_thread_state(per_thread, ptr::null_mut());
            return true;
        }
        // Make sure that the preemption thread cannot modify the thread state while
        // it is being archived or restored.
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new((*this).isolate));
        // If there is another thread that was lazily archived then we have to really
        // archive it now.
        if (*this).lazily_archived_thread.is_valid() {
            Self::eagerly_archive_thread(this);
        }
        let per_thread = Isolate::find_per_thread_data_for_this_thread((*this).isolate);
        if per_thread.is_null() || PerIsolateThreadData::thread_state(per_thread).is_null() {
            // This is a new thread.
            Self::init_thread(this, &raw const access);
            return false;
        }
        // In case multi-cage pointer compression mode is enabled ensure that
        // current thread's cage base values are properly initialized.
        let state = PerIsolateThreadData::thread_state(per_thread);
        let mut from = ThreadState::data(state);
        from = HandleScopeImplementer::restore_thread(Isolate::handle_scope_implementer((*this).isolate), from);
        from = Isolate::restore_thread((*this).isolate, from);
        from = Relocatable::restore_state((*this).isolate, from);
        // Stack guard should be restored before Debug, etc. since Debug etc. might
        // depend on a correct stack guard.
        from = StackGuard::restore_stack_guard(Isolate::stack_guard((*this).isolate), from);
        from = Debug::restore_debug(Isolate::debug((*this).isolate), from);
        from = Stack::restore_stack(Isolate::regexp_stack((*this).isolate), from);
        from = Bootstrapper::restore_state(Isolate::bootstrapper((*this).isolate), from);
        PerIsolateThreadData::set_thread_state(per_thread, ptr::null_mut());
        ThreadState::set_id(state, ThreadId::invalid());
        ThreadState::unlink(state);
        ThreadState::link_into(state, ThreadStateList::FREE_LIST);
        true
    }

    pub unsafe fn lock(this: *mut Self) {
        Mutex::lock(&raw mut (*this).mutex);
        __atomic_base::store(&raw mut (*this).mutex_owner.base, ThreadId::current(), MEMORY_ORDER_RELAXED);
        rt::dcheck!(Self::is_locked_by_current_thread(this));
    }

    pub unsafe fn unlock(this: *mut Self) {
        __atomic_base::store(&raw mut (*this).mutex_owner.base, ThreadId::invalid(), MEMORY_ORDER_RELAXED);
        Mutex::unlock(&raw mut (*this).mutex);
    }
}

pub unsafe fn archive_space_per_thread() -> i32 {
    HandleScopeImplementer::archive_space_per_thread()
        .wrapping_add(Isolate::archive_space_per_thread())
        .wrapping_add(Debug::archive_space_per_thread())
        .wrapping_add(StackGuard::archive_space_per_thread())
        .wrapping_add(Stack::archive_space_per_thread())
        .wrapping_add(Bootstrapper::archive_space_per_thread())
        .wrapping_add(Relocatable::archive_space_per_thread())
}

impl ThreadState {
    pub unsafe fn construct(this: *mut Self, thread_manager: *mut ThreadManager) {
        (*this).id = ThreadId::invalid();
        (*this).data = ptr::null_mut();
        (*this).next = this;
        (*this).previous = this;
        (*this).thread_manager = thread_manager;
    }

    pub unsafe fn destroy(this: *mut Self) { delete_array((*this).data); }

    pub unsafe fn allocate_space(this: *mut Self) {
        (*this).data = new_array::<i8>(archive_space_per_thread() as usize);
    }

    pub unsafe fn unlink(this: *mut Self) {
        (*(*this).next).previous = (*this).previous;
        (*(*this).previous).next = (*this).next;
    }

    pub unsafe fn link_into(this: *mut Self, list: ThreadStateList) {
        let flying_anchor: *mut Self = if matches!(list, ThreadStateList::FREE_LIST) {
            (*(*this).thread_manager).free_anchor
        } else {
            (*(*this).thread_manager).in_use_anchor
        };
        (*this).next = (*flying_anchor).next;
        (*this).previous = flying_anchor;
        (*flying_anchor).next = this;
        (*(*this).next).previous = this;
    }
}

impl ThreadManager {
    pub unsafe fn get_free_thread_state(this: *mut Self) -> *mut ThreadState {
        let gotten = (*(*this).free_anchor).next;
        if gotten == (*this).free_anchor {
            let new_thread_state = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
            ThreadState::construct(new_thread_state, this);
            ThreadState::allocate_space(new_thread_state);
            return new_thread_state;
        }
        gotten
    }

    /// Iterate over in-use states.
    /// Gets the first in the list of archived threads.
    pub unsafe fn first_thread_state_in_use(this: *mut Self) -> *mut ThreadState {
        ThreadState::next((*this).in_use_anchor)
    }
}

impl ThreadState {
    /// Returns nullptr after the last one.
    pub unsafe fn next(this: *mut Self) -> *mut Self {
        if (*this).next == (*(*this).thread_manager).in_use_anchor {
            return ptr::null_mut();
        }
        (*this).next
    }
}

impl ThreadManager {
    /// Thread ids must start with 1, because in TLS having thread id 0 can't
    /// be distinguished from not having a thread id at all (since NULL is
    /// defined as 0.)
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).mutex_owner = AtomicThreadId::from_value(ThreadId::invalid());
        (*this).lazily_archived_thread = ThreadId::invalid();
        (*this).lazily_archived_thread_state = ptr::null_mut();
        (*this).free_anchor = ptr::null_mut();
        (*this).in_use_anchor = ptr::null_mut();
        (*this).isolate = isolate;
        let p = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
        ThreadState::construct(p, this);
        (*this).free_anchor = p;
        let p_2 = rt::operator_new(size_of::<ThreadState>()) as *mut ThreadState;
        ThreadState::construct(p_2, this);
        (*this).in_use_anchor = p_2;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::delete_thread_state_list(this, (*this).free_anchor);
        Self::delete_thread_state_list(this, (*this).in_use_anchor);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    pub unsafe fn delete_thread_state_list(this: *mut Self, anchor: *mut ThreadState) {
        // The list starts and ends with the anchor.
        let mut current = (*anchor).next;
        while current != anchor {
            let next = (*current).next;
            if !current.is_null() {
                ThreadState::destroy(current);
                rt::operator_delete(current as *mut rt::c_void);
            }
            current = next;
        }
        if !anchor.is_null() {
            ThreadState::destroy(anchor);
            rt::operator_delete(anchor as *mut rt::c_void);
        }
    }

    pub unsafe fn archive_thread(this: *mut Self) {
        rt::dcheck!((*this).lazily_archived_thread.eq(ThreadId::invalid()));
        rt::dcheck!(!Self::is_archived(this));
        rt::dcheck!(Self::is_locked_by_current_thread(this));
        let state = Self::get_free_thread_state(this);
        ThreadState::unlink(state);
        let per_thread = Isolate::find_or_allocate_per_thread_data_for_this_thread((*this).isolate);
        PerIsolateThreadData::set_thread_state(per_thread, state);
        (*this).lazily_archived_thread = ThreadId::current();
        (*this).lazily_archived_thread_state = state;
        // DCHECK_EQ(state->id(), base::ThreadId::invalid());
        ThreadState::set_id(state, Self::current_id(this));
        // DCHECK_NE(state->id(), base::ThreadId::invalid());
    }

    pub unsafe fn eagerly_archive_thread(this: *mut Self) {
        rt::dcheck!(Self::is_locked_by_current_thread(this));
        let state = (*this).lazily_archived_thread_state;
        ThreadState::link_into(state, ThreadStateList::IN_USE_LIST);
        let mut to = ThreadState::data(state);
        // Ensure that data containing GC roots are archived first, and handle them
        // in ThreadManager::iterate(RootVisitor*).
        to = HandleScopeImplementer::archive_thread(Isolate::handle_scope_implementer((*this).isolate), to);
        to = Isolate::archive_thread((*this).isolate, to);
        to = Relocatable::archive_state((*this).isolate, to);
        to = StackGuard::archive_stack_guard(Isolate::stack_guard((*this).isolate), to);
        to = Debug::archive_debug(Isolate::debug((*this).isolate), to);
        to = Stack::archive_stack(Isolate::regexp_stack((*this).isolate), to);
        to = Bootstrapper::archive_state(Isolate::bootstrapper((*this).isolate), to);
        (*this).lazily_archived_thread = ThreadId::invalid();
        (*this).lazily_archived_thread_state = ptr::null_mut();
    }

    pub unsafe fn free_thread_resources(this: *mut Self) {
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        rt::dcheck!(!Isolate::has_exception((*this).isolate));
        rt::dcheck!(Isolate::try_catch_handler((*this).isolate).is_null());
        HandleScopeImplementer::free_thread_resources(Isolate::handle_scope_implementer((*this).isolate));
        Isolate::free_thread_resources((*this).isolate);
        StackGuard::free_thread_resources(Isolate::stack_guard((*this).isolate));
        Stack::free_thread_resources(Isolate::regexp_stack((*this).isolate));
        Bootstrapper::free_thread_resources(Isolate::bootstrapper((*this).isolate));
    }

    pub unsafe fn is_archived(this: *mut Self) -> bool {
        let data = Isolate::find_per_thread_data_for_this_thread((*this).isolate);
        !data.is_null() && !PerIsolateThreadData::thread_state(data).is_null()
    }

    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        // Expecting no threads during serialization/deserialization
        let mut state = Self::first_thread_state_in_use(this);
        while !state.is_null() {
            let mut data = ThreadState::data(state);
            data = HandleScopeImplementer::iterate_with_storage(v, data);
            data = Isolate::iterate_with_thread_storage((*this).isolate, v, data);
            data = Relocatable::iterate(v, data);
            data = StackGuard::iterate(v, data);
            data = Debug::iterate_with_thread_storage(v, data);
            state = ThreadState::next(state);
        }
    }

    pub unsafe fn iterate_archived_threads(this: *mut Self, v: *mut ThreadVisitor) {
        let mut state = Self::first_thread_state_in_use(this);
        while !state.is_null() {
            let mut data = ThreadState::data(state);
            data = data.offset(HandleScopeImplementer::archive_space_per_thread() as isize);
            Isolate::iterate_thread((*this).isolate, v, data);
            state = ThreadState::next(state);
        }
    }

    pub unsafe fn current_id(this: *mut Self) -> ThreadId { ThreadId::current() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/v8threads.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
