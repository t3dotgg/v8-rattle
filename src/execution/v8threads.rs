// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/v8threads.cc, src/execution/v8threads.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_locker::{Locker, Unlocker};
use crate::lib::atomic::{AtomicBaseFalse, AtomicThreadId, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::src::base::atomicops::relaxed_store_isize;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::thread_id::ThreadId;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{ExecutionAccess, Isolate};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::objects::Relocatable;
use crate::src::objects::visitors::RootVisitor;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::utils::allocation::{delete_array, new_array};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadState {
    pub id: ThreadId,
    pub data: Ptr<i8>,
    pub next: Ptr<ThreadState>,
    pub previous: Ptr<ThreadState>,
    pub thread_manager: Ptr<ThreadManager>,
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
    pub unsafe fn set_id(&self, id: ThreadId) { self.m().id = id; }

    /// Get data area for archiving a thread.
    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl ThreadVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(THREAD_VISITOR_VTABLE)) } }

    /// ThreadLocalTop may be only available during this call.
    #[inline(always)]
    pub unsafe fn visit_thread(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        ((*self.p().cast::<Ptr<ThreadVisitorVtable>>()).visit_thread)(self.p().raw(), isolate.raw(), top.raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub mutex: Mutex,
    pub mutex_owner: AtomicThreadId,
    pub lazily_archived_thread: ThreadId,
    pub lazily_archived_thread_state: Ptr<ThreadState>,
    /// In the following two lists there is always at least one object on the list.
    /// The first object is a flying anchor that is only there to simplify linking
    /// and unlinking.
    /// Head of linked list of free states.
    pub free_anchor: Ptr<ThreadState>,
    /// Head of linked list of states in use.
    pub in_use_anchor: Ptr<ThreadState>,
    pub isolate: Ptr<Isolate>,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn is_locked_by_current_thread(&self) -> bool {
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::load(&self.mutex_owner, MEMORY_ORDER_RELAXED)
            .eq(ThreadId::current())
    }

    #[inline]
    pub unsafe fn is_locked_by_thread(&self, id: ThreadId) -> bool {
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::load(&self.mutex_owner, MEMORY_ORDER_RELAXED)
            .eq(id)
    }
}

/// Track whether this V8 instance has ever called v8::Locker. This allows the
/// API code to verify that the lock is always held when V8 is being entered.
pub static G_LOCKER_WAS_EVER_USED: rt::Global<isize> = rt::Global::new(0);

impl Locker {
    /// Once the Locker is initialized, the current thread will be guaranteed to have
    /// the lock for a given isolate.
    pub unsafe fn initialize(&self, isolate: Ptr<v8_isolate::Isolate>) {
        rt::dcheck!(!isolate.is_null());
        self.m().has_lock = false;
        self.m().top_level = true;
        self.m().isolate = isolate.cast();
        // Record that the Locker has been used at least once.
        relaxed_store_isize(G_LOCKER_WAS_EVER_USED.p().raw(), 1);
        self.isolate.set_was_locker_ever_used();
        // Get the big lock if necessary.
        if !self.isolate.thread_manager().is_locked_by_current_thread() {
            self.isolate.thread_manager().lock();
            self.m().has_lock = true;
            // This may be a locker within an unlocker in which case we have to
            // get the saved state for this thread and restore it.
            if self.isolate.thread_manager().restore_thread() {
                self.m().top_level = false;
            }
        }
        rt::dcheck!(self.isolate.thread_manager().is_locked_by_current_thread());
    }

    /// Returns whether or not the locker for a given isolate, is locked by the
    /// current thread.
    pub unsafe fn is_locked(isolate: Ptr<v8_isolate::Isolate>) -> bool {
        rt::dcheck!(!isolate.is_null());
        let i_isolate = isolate.cast::<Isolate>();
        i_isolate.thread_manager().is_locked_by_current_thread()
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.isolate.thread_manager().is_locked_by_current_thread());
        if self.has_lock {
            if self.top_level {
                self.isolate.thread_manager().free_thread_resources();
            } else {
                self.isolate.thread_manager().archive_thread();
            }
            self.isolate.thread_manager().unlock();
        }
    }
}

impl Unlocker {
    pub unsafe fn initialize(&self, isolate: Ptr<v8_isolate::Isolate>) {
        rt::dcheck!(!isolate.is_null());
        self.m().isolate = isolate.cast();
        rt::dcheck!(self.isolate.thread_manager().is_locked_by_current_thread());
        self.isolate.thread_manager().archive_thread();
        self.isolate.thread_manager().unlock();
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.isolate.thread_manager().is_locked_by_current_thread());
        self.isolate.thread_manager().lock();
        self.isolate.thread_manager().restore_thread();
    }
}

impl ThreadManager {
    pub unsafe fn init_thread(&self, lock: Ptr<ExecutionAccess>) {
        self.isolate.initialize_thread_local();
        self.isolate.stack_guard().init_thread(lock);
        self.isolate.debug().init_thread(lock);
    }

    pub unsafe fn restore_thread(&self) -> bool {
        rt::dcheck!(self.is_locked_by_current_thread());
        // First check whether the current thread has been 'lazily archived', i.e.
        // not archived at all.  If that is the case we put the state storage we
        // had prepared back in the free list, since we didn't need it after all.
        let a = ThreadId::current();
        if self.lazily_archived_thread.eq(a) {
            self.m().lazily_archived_thread = ThreadId::invalid();
            let per_thread = self.isolate.find_per_thread_data_for_this_thread();
            rt::dcheck!(!per_thread.is_null());
            rt::dcheck!(per_thread.thread_state() == self.lazily_archived_thread_state);
            self.lazily_archived_thread_state.set_id(ThreadId::invalid());
            self.lazily_archived_thread_state.link_into(ThreadStateList::FREE_LIST);
            self.m().lazily_archived_thread_state = Ptr::null();
            per_thread.set_thread_state(Ptr::null());
            return true;
        }
        // Make sure that the preemption thread cannot modify the thread state while
        // it is being archived or restored.
        rt::scoped!(ExecutionAccess, access = ExecutionAccess::new(self.isolate));
        // If there is another thread that was lazily archived then we have to really
        // archive it now.
        if self.lazily_archived_thread.is_valid() {
            self.eagerly_archive_thread();
        }
        let per_thread = self.isolate.find_per_thread_data_for_this_thread();
        if per_thread.is_null() || per_thread.thread_state().is_null() {
            // This is a new thread.
            self.init_thread(access.p());
            return false;
        }
        // In case multi-cage pointer compression mode is enabled ensure that
        // current thread's cage base values are properly initialized.
        let state = per_thread.thread_state();
        let mut from = state.data();
        from = self.isolate.handle_scope_implementer().restore_thread(from);
        from = self.isolate.restore_thread(from);
        from = Relocatable::restore_state(self.isolate, from);
        // Stack guard should be restored before Debug, etc. since Debug etc. might
        // depend on a correct stack guard.
        from = self.isolate.stack_guard().restore_stack_guard(from);
        from = self.isolate.debug().restore_debug(from);
        from = self.isolate.regexp_stack().restore_stack(from);
        from = self.isolate.bootstrapper().restore_state(from);
        per_thread.set_thread_state(Ptr::null());
        state.set_id(ThreadId::invalid());
        state.unlink();
        state.link_into(ThreadStateList::FREE_LIST);
        true
    }

    pub unsafe fn lock(&self) {
        Mutex::lock(self.mutex.p().raw());
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::store(
            &self.mutex_owner,
            ThreadId::current(),
            MEMORY_ORDER_RELAXED,
        );
        rt::dcheck!(self.is_locked_by_current_thread());
    }

    pub unsafe fn unlock(&self) {
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::store(
            &self.mutex_owner,
            ThreadId::invalid(),
            MEMORY_ORDER_RELAXED,
        );
        Mutex::unlock(self.mutex.p().raw());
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
    pub unsafe fn construct(&self, thread_manager: Ptr<ThreadManager>) {
        self.m().id = ThreadId::invalid();
        self.m().data = Ptr::null();
        self.m().next = self.p();
        self.m().previous = self.p();
        self.m().thread_manager = thread_manager;
    }

    pub unsafe fn destroy(&self) { delete_array(self.data); }

    pub unsafe fn allocate_space(&self) { self.m().data = new_array::<i8>(archive_space_per_thread() as usize); }

    pub unsafe fn unlink(&self) {
        self.next.m().previous = self.previous;
        self.previous.m().next = self.next;
    }

    pub unsafe fn link_into(&self, list: ThreadStateList) {
        let flying_anchor: Ptr<Self> = if matches!(list, ThreadStateList::FREE_LIST) {
            self.thread_manager.free_anchor
        } else {
            self.thread_manager.in_use_anchor
        };
        self.m().next = flying_anchor.next;
        self.m().previous = flying_anchor;
        flying_anchor.m().next = self.p();
        self.next.m().previous = self.p();
    }
}

impl ThreadManager {
    pub unsafe fn get_free_thread_state(&self) -> Ptr<ThreadState> {
        let gotten = self.free_anchor.next;
        if gotten == self.free_anchor {
            let new_thread_state = rt::operator_new(size_of::<ThreadState>()).cast::<ThreadState>();
            new_thread_state.construct(self.p());
            new_thread_state.allocate_space();
            return new_thread_state;
        }
        gotten
    }

    /// Iterate over in-use states.
    /// Gets the first in the list of archived threads.
    pub unsafe fn first_thread_state_in_use(&self) -> Ptr<ThreadState> { self.in_use_anchor.next() }
}

impl ThreadState {
    /// Returns nullptr after the last one.
    pub unsafe fn next(&self) -> Ptr<Self> {
        if self.next == self.thread_manager.in_use_anchor {
            return Ptr::null();
        }
        self.next
    }
}

impl ThreadManager {
    /// Thread ids must start with 1, because in TLS having thread id 0 can't
    /// be distinguished from not having a thread id at all (since NULL is
    /// defined as 0.)
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.mutex.construct();
        self.m().mutex_owner = AtomicThreadId::from_value(ThreadId::invalid());
        self.m().lazily_archived_thread = ThreadId::invalid();
        self.m().lazily_archived_thread_state = Ptr::null();
        self.m().free_anchor = Ptr::null();
        self.m().in_use_anchor = Ptr::null();
        self.m().isolate = isolate;
        let p = rt::operator_new(size_of::<ThreadState>()).cast::<ThreadState>();
        p.construct(self.p());
        self.m().free_anchor = p;
        let p_2 = rt::operator_new(size_of::<ThreadState>()).cast::<ThreadState>();
        p_2.construct(self.p());
        self.m().in_use_anchor = p_2;
    }

    pub unsafe fn destroy(&self) {
        self.delete_thread_state_list(self.free_anchor);
        self.delete_thread_state_list(self.in_use_anchor);
        self.mutex.destroy();
    }

    pub unsafe fn delete_thread_state_list(&self, anchor: Ptr<ThreadState>) {
        // The list starts and ends with the anchor.
        let mut current = anchor.next;
        while current != anchor {
            let next = current.next;
            if !current.is_null() {
                current.destroy();
                rt::operator_delete(current.cast::<rt::c_void>());
            }
            current = next;
        }
        if !anchor.is_null() {
            anchor.destroy();
            rt::operator_delete(anchor.cast::<rt::c_void>());
        }
    }

    pub unsafe fn archive_thread(&self) {
        rt::dcheck!(self.lazily_archived_thread.eq(ThreadId::invalid()));
        rt::dcheck!(!self.is_archived());
        rt::dcheck!(self.is_locked_by_current_thread());
        let state = self.get_free_thread_state();
        state.unlink();
        let per_thread = self.isolate.find_or_allocate_per_thread_data_for_this_thread();
        per_thread.set_thread_state(state);
        self.m().lazily_archived_thread = ThreadId::current();
        self.m().lazily_archived_thread_state = state;
        // DCHECK_EQ(state->id(), base::ThreadId::invalid());
        state.set_id(self.current_id());
        // DCHECK_NE(state->id(), base::ThreadId::invalid());
    }

    pub unsafe fn eagerly_archive_thread(&self) {
        rt::dcheck!(self.is_locked_by_current_thread());
        let state = self.lazily_archived_thread_state;
        state.link_into(ThreadStateList::IN_USE_LIST);
        let mut to = state.data();
        // Ensure that data containing GC roots are archived first, and handle them
        // in ThreadManager::iterate(RootVisitor*).
        to = self.isolate.handle_scope_implementer().archive_thread(to);
        to = self.isolate.archive_thread(to);
        to = Relocatable::archive_state(self.isolate, to);
        to = self.isolate.stack_guard().archive_stack_guard(to);
        to = self.isolate.debug().archive_debug(to);
        to = self.isolate.regexp_stack().archive_stack(to);
        to = self.isolate.bootstrapper().archive_state(to);
        self.m().lazily_archived_thread = ThreadId::invalid();
        self.m().lazily_archived_thread_state = Ptr::null();
    }

    pub unsafe fn free_thread_resources(&self) {
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        rt::dcheck!(!self.isolate.has_exception());
        rt::dcheck!(self.isolate.try_catch_handler().is_null());
        self.isolate.handle_scope_implementer().free_thread_resources();
        self.isolate.free_thread_resources();
        self.isolate.stack_guard().free_thread_resources();
        self.isolate.regexp_stack().free_thread_resources();
        self.isolate.bootstrapper().free_thread_resources();
    }

    pub unsafe fn is_archived(&self) -> bool {
        let data = self.isolate.find_per_thread_data_for_this_thread();
        !data.is_null() && !data.thread_state().is_null()
    }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        // Expecting no threads during serialization/deserialization
        let mut state = self.first_thread_state_in_use();
        while !state.is_null() {
            let mut data = state.data();
            data = HandleScopeImplementer::iterate_with_storage(v, data);
            data = self.isolate.iterate_with_thread_storage(v, data);
            data = Relocatable::iterate(v, data);
            data = StackGuard::iterate(v, data);
            data = Debug::iterate_with_thread_storage(v, data);
            state = state.next();
        }
    }

    pub unsafe fn iterate_archived_threads(&self, v: Ptr<ThreadVisitor>) {
        let mut state = self.first_thread_state_in_use();
        while !state.is_null() {
            let mut data = state.data();
            data = data.offset(HandleScopeImplementer::archive_space_per_thread() as isize);
            self.isolate.iterate_thread(v, data);
            state = state.next();
        }
    }

    pub unsafe fn current_id(&self) -> ThreadId { ThreadId::current() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/v8threads.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
