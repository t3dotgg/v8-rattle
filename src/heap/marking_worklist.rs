// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-worklist-inl.h, src/heap/marking-worklist.cc, src/heap/marking-worklist.h

use std::marker::PhantomData;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::{any_of_2, for_each, for_each_wrap_iter};
use crate::lib::functional::__hash_impl;
use crate::lib::hash_table::{HashNodeU32Usize, __hash_const_iterator};
use crate::lib::memory::{UniquePtrHeapObject, allocator, default_delete, make_unique_tagged_worklist, unique_ptr};
use crate::lib::string::{add_str, string};
use crate::lib::unordered_map::{UnorderedMapU32ContextHash, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorWorklistLocal, vector};
use crate::src::copies::lib::algorithm::all_of_context_worklist_pair;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

// We piggyback on marking to compute object sizes per native context that is
// needed for the new memory measurement API. The algorithm works as follows:
// 1) At the start of marking we create a marking worklist for each context.
//    The existing shared, on_hold, and embedder worklists continue to work
//    as they did before, but they hold objects that are not attributed to any
//    context yet.
// 2) Each marker has an active worklist where it pushes newly discovered
//    objects. Initially the shared worklist is set as active for all markers.
// 3) When a marker pops an object from the active worklist:
//    a) It checks if the object has a known context (e.g. JSObjects, Maps,
//       Contexts know the context they belong to). If that's the case, then
//       the marker changes its active worklist to the worklist corresponding
//       to the context of the object.
//    b) It account the size of object to the active context.
//    c) It visits all pointers in the object and pushes new objects onto the
//       active worklist.
// 4) When the active worklist becomes empty the marker selects any other
//    non-empty worklist as the active worklist.
// 5) The write barrier pushes onto the shared worklist.
//
// The main invariant for context worklists:
//    If object X is in the worklist of context C, then either
//    a) X has a context and that context is C.
//    b) X is retained by object Y that has context C.
//
// The algorithm allows us to attribute context-independent objects such as
// strings, numbers, FixedArrays to their retaining contexts. The algorithm is
// not precise for context-independent objects that are shared between multiple
// contexts. Such objects may be attributed to any retaining context.

/// Named pair of native context address and its marking worklist.
/// Since native contexts are allocated in the old generation, their addresses
/// a stable across Scavenges and stay valid throughout the marking phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextWorklistPair {
    pub context: usize,
    pub worklist: UniquePtrHeapObject,
}

impl ContextWorklistPair {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { context: other.context, worklist: UniquePtrHeapObject::new_move(other.worklist.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.worklist.destroy::<(), (), (), ()>(); }
}

rt::forward!(ContextWorklistPair as NewWithZone<Ptr<ContextWorklistPair>, false, (), (), (), false>: new(other: Ptr<ContextWorklistPair>) -> Self = Self::new_move);

impl rt::Destroy for ContextWorklistPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextWorklistPair) { ContextWorklistPair::destroy(&*this) }
}

/// A helper class that owns all global marking worklists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    /// Worklist used for most objects.
    pub default: Worklist<TaggedHeapObject, 64>,
    /// Concurrent marking uses this worklist to bail out of marking objects
    /// in new space's linear allocation area. Used to avoid black allocation
    /// for new space. This allow the compiler to remove write barriers
    /// for freshly allocatd objects.
    pub on_hold: Worklist<TaggedHeapObject, 64>,
    /// Worklist used for objects that are attributed to contexts that are
    /// not being measured.
    pub other: Worklist<TaggedHeapObject, 64>,
    /// Per-context worklists. Objects are in the `default` worklist by default.
    pub context_worklists: vector<ContextWorklistPair, allocator<ContextWorklistPair>>,
    pub worklist_by_context: UnorderedMapU32ContextHash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextHash {
    pub _empty: u8,
}

impl ContextHash {
    #[inline(always)]
    pub unsafe fn call(self, context: usize) -> usize {
        __hash_impl::<usize> { _empty: 0, _of: PhantomData }.call(context)
    }
}

impl MarkingWorklists {
    /// Fake addresses of special contexts used for per-context accounting.
    /// - SHARED_CONTEXT is for objects that are not attributed to any context.
    /// - OTHER_CONTEXT is for objects that are attributed to contexts that are
    ///   not being measured.
    pub const SHARED_CONTEXT: usize = 0;

    pub const OTHER_CONTEXT: usize = 8;

    #[inline]
    pub unsafe fn construct(&self) {
        self.default.construct();
        self.on_hold.construct();
        self.other.construct();
        self.m().context_worklists = vector::<ContextWorklistPair, allocator<ContextWorklistPair>>::new();
        self.m().worklist_by_context = UnorderedMapU32ContextHash::new();
    }

    /// Worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.worklist_by_context.destroy_2();
        self.context_worklists.destroy_2();
        self.other.destroy();
        self.on_hold.destroy();
        self.default.destroy();
    }

    #[inline]
    pub unsafe fn default_worklist(&self) -> Ptr<Worklist<TaggedHeapObject, 64>> { self.default.p() }

    #[inline]
    pub unsafe fn on_hold(&self) -> Ptr<Worklist<TaggedHeapObject, 64>> { self.on_hold.p() }

    #[inline]
    pub unsafe fn other(&self) -> Ptr<Worklist<TaggedHeapObject, 64>> { self.other.p() }

    /// A list of (context, worklist) pairs that was set up at the start of
    /// marking by create_context_worklists.
    #[inline]
    pub unsafe fn context_worklists(&self) -> Ptr<vector<ContextWorklistPair, allocator<ContextWorklistPair>>> {
        self.context_worklists.p()
    }

    #[inline]
    pub unsafe fn is_per_context_mode(&self) -> bool { !self.context_worklists.empty() }
}

impl rt::Destroy for MarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists) { MarkingWorklists::destroy(&*this) }
}

/// A thread-local view of the marking worklists. It owns all local marking
/// worklists and keeps track of the currently active local marking worklist
/// for per-context marking. In order to avoid additional indirections for
/// pushing and popping entries, the active worklist is not a pointer to
/// Local but an actual instance of Local with the following invariants:
/// - active_owner == worklist_by_context[active_context].get()
/// - *active_owner is empty (all fields are null) because its content has
///   been moved to active.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocal {
    /// Points to either `default`, `other` or to a per-context worklist.
    pub active: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
    pub default: WorklistLocal<TaggedHeapObject, 64>,
    pub on_hold: WorklistLocal<TaggedHeapObject, 64>,
    pub other: WorklistLocal<TaggedHeapObject, 64>,
    pub active_context: usize,
    pub is_per_context_mode: bool,
    pub context_worklists: VectorWorklistLocal,
    pub worklist_by_context: Ptr<UnorderedMapU32ContextHash>,
    pub cpp_marking_state: unique_ptr<CppMarkingState, default_delete<CppMarkingState>>,
}

impl MarkingWorklistsLocal {
    pub const SHARED_CONTEXT: usize = MarkingWorklists::SHARED_CONTEXT;

    pub const OTHER_CONTEXT: usize = MarkingWorklists::OTHER_CONTEXT;
}

pub static NO_CPP_MARKING_STATE: rt::Const<Ptr<rt::c_void>> = rt::Const::new(rt::zeroed());

impl MarkingWorklistsLocal {
    /// Local worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.cpp_marking_state.destroy::<(), (), (), ()>();
        self.context_worklists.destroy_2();
        self.other.destroy();
        self.on_hold.destroy();
        self.default.destroy();
    }

    /// Returns the context of the active worklist.
    #[inline]
    pub unsafe fn context(&self) -> usize { self.active_context }

    #[inline]
    pub unsafe fn is_per_context_mode(&self) -> bool { self.is_per_context_mode }

    #[inline]
    pub unsafe fn cpp_marking_state(&self) -> Ptr<CppMarkingState> { self.cpp_marking_state.get() }
}

impl rt::Destroy for MarkingWorklistsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklistsLocal) { MarkingWorklistsLocal::destroy(&*this) }
}

impl MarkingWorklistsLocal {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn push(&self, object: TaggedHeapObject) { self.active.push(object); }

    #[inline]
    pub unsafe fn pop(&self, object: Ptr<TaggedHeapObject>) -> bool {
        if self.active.pop(object) {
            return true;
        }
        if !self.is_per_context_mode {
            return false;
        }
        // The active worklist is empty. Find any other non-empty worklist and
        // switch the active worklist to it.
        self.pop_context(object)
    }

    #[inline]
    pub unsafe fn push_on_hold(&self, object: TaggedHeapObject) { self.on_hold.push(object); }

    #[inline]
    pub unsafe fn pop_on_hold(&self, object: Ptr<TaggedHeapObject>) -> bool { self.on_hold.pop(object) }

    #[inline]
    pub unsafe fn switch_to_context(&self, context: usize) -> usize {
        if context == self.active_context {
            return context;
        }
        self.switch_to_context_slow(context)
    }

    #[inline]
    pub unsafe fn switch_to_context_impl(&self, context: usize, worklist: Ptr<WorklistLocal<TaggedHeapObject, 64>>) {
        self.m().active = worklist;
        self.m().active_context = context;
    }

    /// Publishes CppHeap objects.
    #[inline]
    pub unsafe fn publish_cpp_heap_objects(&self) {
        if !self.cpp_marking_state.to_bool() {
            return;
        }
        self.cpp_marking_state.publish();
    }
}

impl MarkingWorklists {
    pub unsafe fn clear(&self) {
        self.default.clear();
        self.on_hold.clear();
        self.other.clear();
        for cw in rt::each(self.context_worklists.begin_mut().__i, self.context_worklists.end_mut().__i) {
            cw.worklist.arrow().clear();
        }
        self.release_context_worklists();
    }

    pub unsafe fn print(&self) {
        Self::print_worklist(c"default".p(), self.default.p());
        Self::print_worklist(c"on_hold".p(), self.on_hold.p());
        if self.is_per_context_mode() {
            Self::print_worklist(c"other".p(), self.other.p());
            for_each(
                self.context_worklists.begin_mut(),
                self.context_worklists.end_mut(),
                MarkingWorklistsPrintClosure { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsPrintClosure {
    pub _empty: u8,
}

impl MarkingWorklistsPrintClosure {
    #[inline]
    pub unsafe fn call(&self, context_worklist: Ptr<ContextWorklistPair>) {
        rt::temp!(t, string);
        to_string_usize(t.p().raw(), context_worklist.context);
        rt::object!(string, t_2 = add_str(c"context".p(), t.live()));
        MarkingWorklists::print_worklist(t_2.c_str(), context_worklist.worklist.get());
    }
}

impl MarkingWorklists {
    pub unsafe fn is_empty(&self) -> bool {
        if !self.default.is_empty() {
            return false;
        }
        if !self.is_per_context_mode() {
            return true;
        }
        if !self.other.is_empty() {
            return false;
        }
        all_of_context_worklist_pair(
            self.context_worklists.begin(),
            self.context_worklists.end(),
            MarkingWorklistsIsEmptyClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsIsEmptyClosure {
    pub _empty: u8,
}

impl MarkingWorklistsIsEmptyClosure {
    #[inline]
    pub unsafe fn call(&self, context_worklist: ContextWorklistPair) -> bool {
        context_worklist.worklist.arrow().is_empty()
    }
}

impl MarkingWorklists {
    /// This should be invoked at the start of marking with the list of contexts
    /// that require object size accounting.
    pub unsafe fn create_context_worklists(&self, contexts: Ptr<vector<usize, allocator<usize>>>) {
        // DCHECK(context_worklists.empty());
        if contexts.empty() {
            return;
        }
        let num_contexts = contexts.size();
        self.context_worklists.reserve_2(num_contexts);
        self.worklist_by_context.reserve(num_contexts);
        let mut index: u32 = 0;
        for mut context in rt::values(contexts.begin().__i, contexts.end().__i) {
            self.context_worklists.push_back_move_2(Ptr::to(
                &mut rt::scoped(ContextWorklistPair { context, worklist: make_unique_tagged_worklist() }).0,
            ));
            self.worklist_by_context.emplace::<Ptr<usize>, u32, u32>(context.p(), Ptr::to(&mut { index }));
            index = index.wrapping_add(1);
        }
    }

    /// This should be invoked at the end of marking. All worklists must be
    /// empty at that point.
    pub unsafe fn release_context_worklists(&self) {
        self.context_worklists.clear_2();
        self.worklist_by_context.clear_2();
    }

    /// Prints the stats about the global pool of the worklist.
    pub unsafe fn print_worklist(worklist_name: Ptr<i8>, worklist: Ptr<Worklist<TaggedHeapObject, 64>>) {}
}

impl MarkingWorklistsLocal {
    pub unsafe fn construct(
        &self,
        global: Ptr<MarkingWorklists>,
        mut cpp_marking_state: unique_ptr<CppMarkingState, default_delete<CppMarkingState>>,
    ) {
        let _cpp_marking_state = rt::guard(cpp_marking_state.p());
        self.m().active = self.default.p();
        self.m().default = WorklistLocal::new(global.default_worklist());
        self.m().on_hold = WorklistLocal::new(global.on_hold());
        self.m().other = WorklistLocal::new(global.other());
        self.m().active_context = Self::SHARED_CONTEXT;
        self.m().is_per_context_mode = global.is_per_context_mode();
        self.m().context_worklists = VectorWorklistLocal::new();
        self.m().worklist_by_context = global.worklist_by_context.p();
        self.m().cpp_marking_state = unique_ptr::new_move(cpp_marking_state.p());
        if !self.is_per_context_mode {
            return;
        }
        let context_worklists = global.context_worklists();
        self.context_worklists.reserve_2(context_worklists.size());
        for_each_wrap_iter(context_worklists.begin(), context_worklists.end(), LocalClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalClosure {
    pub this_: Ptr<MarkingWorklistsLocal>,
}

impl LocalClosure {
    #[inline]
    pub unsafe fn call(&self, cw: ContextWorklistPair) {
        // DCHECK_EQ(context_worklists.size(), worklist_by_context.at(cw.context));
        self.this_
            .context_worklists
            .emplace_back_with_arg_2::<Ptr<Worklist<TaggedHeapObject, 64>>, Worklist<TaggedHeapObject, 64>>(
                cw.worklist.deref(),
            );
    }
}

impl MarkingWorklistsLocal {
    pub unsafe fn publish(&self) {
        self.default.publish();
        self.on_hold.publish();
        self.other.publish();
        if self.is_per_context_mode {
            let begin = self.worklist_by_context.begin();
            let end = self.worklist_by_context.end();
            while !eq_hash_const_iterator(begin, end) {
                let entry = begin.deref();
                self.context_worklists.index_mut(entry.second as usize).publish();
                begin.inc();
            }
        }
        self.publish_cpp_heap_objects();
    }

    pub unsafe fn is_empty(&self) -> bool {
        // This function checks the on_hold worklist, so it works only for the main
        // thread.
        if !self.active.is_local_empty()
            || !self.on_hold.is_local_empty()
            || !self.active.is_global_empty()
            || !self.on_hold.is_global_empty()
        {
            return false;
        }
        if !self.is_per_context_mode {
            return true;
        }
        if !self.default.is_local_empty()
            || !self.other.is_local_empty()
            || !self.default.is_global_empty()
            || !self.other.is_global_empty()
        {
            return false;
        }
        let begin = self.worklist_by_context.begin();
        let end = self.worklist_by_context.end();
        while !eq_hash_const_iterator(begin, end) {
            let entry = begin.deref();
            let worklist = self.context_worklists.index_mut(entry.second as usize);
            if entry.first != self.active_context && !(worklist.is_local_empty() && worklist.is_global_empty()) {
                self.switch_to_context_impl(entry.first, worklist);
                return false;
            }
            begin.inc();
        }
        true
    }

    pub unsafe fn is_wrapper_empty(&self) -> bool {
        !self.cpp_marking_state.to_bool() || self.cpp_marking_state.is_local_empty()
    }

    /// Publishes the local active marking worklist if its global worklist is
    /// empty. In the per-context marking mode it also publishes the shared
    /// worklist.
    pub unsafe fn share_work(&self) {
        if !self.default.is_local_empty() && self.default.is_global_empty() {
            self.default.publish();
        }
        if !self.is_per_context_mode {
            rt::dcheck!(self.active == self.default.p());
            // DCHECK(other.is_local_empty());
            return;
        }
        if !self.other.is_local_empty() && self.other.is_global_empty() {
            self.other.publish();
        }
        for_each(self.context_worklists.begin_mut(), self.context_worklists.end_mut(), ShareWorkClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShareWorkClosure {
    pub _empty: u8,
}

impl ShareWorkClosure {
    #[inline]
    pub unsafe fn call(&self, worklist: Ptr<WorklistLocal<TaggedHeapObject, 64>>) {
        if !worklist.is_local_empty() && worklist.is_global_empty() {
            worklist.publish();
        }
    }
}

impl MarkingWorklistsLocal {
    /// Publishes the local active marking worklist. Assume per-context marking
    /// mode is not used.
    pub unsafe fn publish_work(&self) {
        rt::dcheck!(!self.is_per_context_mode);
        rt::dcheck!(self.active == self.default.p());
        self.default.publish();
    }

    /// Merges the on-hold worklist to the shared worklist.
    pub unsafe fn merge_on_hold(&self) { self.default.merge(self.on_hold.p()); }

    pub unsafe fn pop_context(&self, object: Ptr<TaggedHeapObject>) -> bool {
        rt::dcheck!(self.is_per_context_mode);
        // As an optimization we first check only the local segments to avoid locks.
        let check_worklist_local = MarkingWorklistsLocalPopContextClosure_3 { this_: self.p(), object };
        if check_worklist_local.call(Self::SHARED_CONTEXT, self.default.p())
            || check_worklist_local.call(Self::OTHER_CONTEXT, self.other.p())
            || any_of_2(
                self.worklist_by_context.begin(),
                self.worklist_by_context.end(),
                MarkingWorklistsLocalPopContextClosure { this_: self.p(), check_worklist_local },
            )
        {
            return true;
        }
        // All local segments are empty. Check global segments.
        let check_worklist_global = MarkingWorklistsLocalPopContextClosure_4 { this_: self.p(), object };
        if check_worklist_global.call(Self::SHARED_CONTEXT, self.default.p())
            || check_worklist_global.call(Self::OTHER_CONTEXT, self.other.p())
            || any_of_2(
                self.worklist_by_context.begin(),
                self.worklist_by_context.end(),
                MarkingWorklistsLocalPopContextClosure_2 { this_: self.p(), check_worklist_global },
            )
        {
            return true;
        }
        // All worklists are empty. Switch to the default shared worklist.
        self.switch_to_context(Self::SHARED_CONTEXT);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_3 {
    pub this_: Ptr<MarkingWorklistsLocal>,
    pub object: Ptr<TaggedHeapObject>,
}

impl MarkingWorklistsLocalPopContextClosure_3 {
    #[inline]
    pub unsafe fn call(&self, context: usize, worklist: Ptr<WorklistLocal<TaggedHeapObject, 64>>) -> bool {
        if context != self.this_.active_context && !worklist.is_local_empty() {
            self.this_.switch_to_context_impl(context, worklist);
            let res = self.this_.active.pop(self.object);
            rt::dcheck!(res);
            return res;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure {
    pub this_: Ptr<MarkingWorklistsLocal>,
    pub check_worklist_local: MarkingWorklistsLocalPopContextClosure_3,
}

impl MarkingWorklistsLocalPopContextClosure {
    #[inline]
    pub unsafe fn call(&self, entry: pair<usize, u32>) -> bool {
        self.check_worklist_local.call(entry.first, self.this_.context_worklists.index_mut(entry.second as usize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_4 {
    pub this_: Ptr<MarkingWorklistsLocal>,
    pub object: Ptr<TaggedHeapObject>,
}

impl MarkingWorklistsLocalPopContextClosure_4 {
    #[inline]
    pub unsafe fn call(&self, context: usize, worklist: Ptr<WorklistLocal<TaggedHeapObject, 64>>) -> bool {
        if context != self.this_.active_context && worklist.pop(self.object) {
            self.this_.switch_to_context_impl(context, worklist);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_2 {
    pub this_: Ptr<MarkingWorklistsLocal>,
    pub check_worklist_global: MarkingWorklistsLocalPopContextClosure_4,
}

impl MarkingWorklistsLocalPopContextClosure_2 {
    #[inline]
    pub unsafe fn call(&self, entry: pair<usize, u32>) -> bool {
        self.check_worklist_global.call(entry.first, self.this_.context_worklists.index_mut(entry.second as usize))
    }
}

impl MarkingWorklistsLocal {
    pub unsafe fn switch_to_context_slow(&self, context: usize) -> usize {
        let mut it = __hash_map_const_iterator::<__hash_const_iterator<Ptr<HashNodeU32Usize>>>::new();
        if context == Self::SHARED_CONTEXT || {
            it = self.worklist_by_context.find(context.p());
            let a = self.worklist_by_context.end();
            eq_hash_const_iterator(it, a)
        } {
            // The context passed is not an actual context:
            // - Shared context that should use the explicit worklist.
            // - This context was created during marking and should use the other
            // bucket.
            if context == Self::SHARED_CONTEXT {
                self.switch_to_context_impl(Self::SHARED_CONTEXT, self.default.p());
            } else {
                self.switch_to_context_impl(Self::OTHER_CONTEXT, self.other.p());
            }
        } else {
            // DCHECK_NE(it, worklist_by_context.end());
            self.switch_to_context_impl(context, self.context_worklists.index_mut(it.second as usize));
        }
        self.active_context
    }

    pub unsafe fn switch_to_shared_for_testing(&self) -> usize { self.switch_to_context(Self::SHARED_CONTEXT) }
}
