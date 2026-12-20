// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-worklist-inl.h, src/heap/marking-worklist.cc, src/heap/marking-worklist.h

use crate::experimental::fuzztests::modules_fuzztest::{Construct, Destroy, New};
use crate::lib::algorithm::{any_of_3, for_each_ptr___wrap_iter, for_each_ptr___wrap_iter_2};
use crate::lib::functional::__hash_impl;
use crate::lib::hash_table::{HashNodeU32Usize, __hash_const_iterator};
use crate::lib::memory::{UniquePtrCppMarkingState, UniquePtrHeapObjectTaggedWorklist, make_unique_3};
use crate::lib::string::{add_str_move, basic_string};
use crate::lib::unordered_map::{UnorderedMapU32ContextHash, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorContextWorklistPair, VectorElementOfImplCorpusTypeAllocator, VectorWorklistLocal};
use crate::src::base::container_utils;
use crate::src::builtins::builtins_array_gen;
use crate::src::codegen::compiler;
use crate::src::compiler::js_operator::Call;
use crate::src::copies::lib::algorithm::all_of_context_worklist_pair;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::third_party::libc__::src::src::string::to_string_usize;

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
    pub worklist: UniquePtrHeapObjectTaggedWorklist,
}

impl ContextWorklistPair {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { context: (*p1).context, worklist: UniquePtrHeapObjectTaggedWorklist::new_move(&raw mut (*p1).worklist) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrHeapObjectTaggedWorklist::destroy_2::<()>(&raw mut (*this).worklist);
    }
}

impl New<*mut ContextWorklistPair, false, (), (), (), false> for ContextWorklistPair {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ContextWorklistPair::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ContextWorklistPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ContextWorklistPair::destroy(this) }
}

impl rt::Destroy for ContextWorklistPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextWorklistPair) { ContextWorklistPair::destroy(this) }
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
    pub context_worklists: VectorContextWorklistPair,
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
        __hash_impl::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(context)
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
    pub unsafe fn construct(this: *mut Self) {
        Worklist::<TaggedHeapObject, 64>::construct(&raw mut (*this).default);
        Worklist::<TaggedHeapObject, 64>::construct(&raw mut (*this).on_hold);
        Worklist::<TaggedHeapObject, 64>::construct(&raw mut (*this).other);
        (*this).context_worklists = VectorContextWorklistPair::new();
        (*this).worklist_by_context = UnorderedMapU32ContextHash::new();
    }

    /// Worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapU32ContextHash::destroy(&raw mut (*this).worklist_by_context);
        VectorContextWorklistPair::destroy_2(&raw mut (*this).context_worklists);
        Worklist::<TaggedHeapObject, 64>::destroy(&raw mut (*this).other);
        Worklist::<TaggedHeapObject, 64>::destroy(&raw mut (*this).on_hold);
        Worklist::<TaggedHeapObject, 64>::destroy(&raw mut (*this).default);
    }

    #[inline]
    pub unsafe fn default_worklist(this: *mut Self) -> *mut Worklist<TaggedHeapObject, 64> { &raw mut (*this).default }

    #[inline]
    pub unsafe fn on_hold(this: *mut Self) -> *mut Worklist<TaggedHeapObject, 64> { &raw mut (*this).on_hold }

    #[inline]
    pub unsafe fn other(this: *mut Self) -> *mut Worklist<TaggedHeapObject, 64> { &raw mut (*this).other }

    /// A list of (context, worklist) pairs that was set up at the start of
    /// marking by create_context_worklists.
    #[inline]
    pub unsafe fn context_worklists(this: *const Self) -> *const VectorContextWorklistPair {
        &raw const (*this).context_worklists
    }

    #[inline]
    pub unsafe fn is_per_context_mode(this: *const Self) -> bool {
        !VectorContextWorklistPair::empty(&raw const (*this).context_worklists)
    }
}

impl rt::Destroy for MarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists) { MarkingWorklists::destroy(this) }
}

impl Construct for MarkingWorklists {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MarkingWorklists::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for MarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MarkingWorklists::destroy(this) }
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
    pub active: *mut WorklistLocal<TaggedHeapObject, 64>,
    pub default: WorklistLocal<TaggedHeapObject, 64>,
    pub on_hold: WorklistLocal<TaggedHeapObject, 64>,
    pub other: WorklistLocal<TaggedHeapObject, 64>,
    pub active_context: usize,
    pub is_per_context_mode: bool,
    pub context_worklists: VectorWorklistLocal,
    pub worklist_by_context: *const UnorderedMapU32ContextHash,
    pub cpp_marking_state: UniquePtrCppMarkingState,
}

impl MarkingWorklistsLocal {
    pub const SHARED_CONTEXT: usize = MarkingWorklists::SHARED_CONTEXT;

    pub const OTHER_CONTEXT: usize = MarkingWorklists::OTHER_CONTEXT;
}

pub static NO_CPP_MARKING_STATE: rt::Const<*mut rt::c_void> = rt::Const::new(rt::zeroed());

impl MarkingWorklistsLocal {
    /// Local worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrCppMarkingState::destroy_2::<()>(&raw mut (*this).cpp_marking_state);
        VectorWorklistLocal::destroy_2(&raw mut (*this).context_worklists);
        WorklistLocal::<TaggedHeapObject, 64>::destroy(&raw mut (*this).other);
        WorklistLocal::<TaggedHeapObject, 64>::destroy(&raw mut (*this).on_hold);
        WorklistLocal::<TaggedHeapObject, 64>::destroy(&raw mut (*this).default);
    }

    /// Returns the context of the active worklist.
    #[inline]
    pub unsafe fn context(this: *const Self) -> usize { (*this).active_context }

    #[inline]
    pub unsafe fn is_per_context_mode(this: *const Self) -> bool { (*this).is_per_context_mode }

    #[inline]
    pub unsafe fn cpp_marking_state(this: *const Self) -> *mut CppMarkingState { (*this).cpp_marking_state.get() }
}

impl rt::Destroy for MarkingWorklistsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklistsLocal) { MarkingWorklistsLocal::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for MarkingWorklistsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MarkingWorklistsLocal::destroy(this) }
}

impl MarkingWorklistsLocal {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn push(this: *mut Self, object: TaggedHeapObject) {
        WorklistLocal::<TaggedHeapObject, 64>::push((*this).active, object);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self, object: *mut TaggedHeapObject) -> bool {
        if WorklistLocal::<TaggedHeapObject, 64>::pop((*this).active, object) {
            return true;
        }
        if !(*this).is_per_context_mode {
            return false;
        }
        // The active worklist is empty. Find any other non-empty worklist and
        // switch the active worklist to it.
        Self::pop_context(this, object)
    }

    #[inline]
    pub unsafe fn push_on_hold(this: *mut Self, object: TaggedHeapObject) {
        WorklistLocal::<TaggedHeapObject, 64>::push(&raw mut (*this).on_hold, object);
    }

    #[inline]
    pub unsafe fn pop_on_hold(this: *mut Self, object: *mut TaggedHeapObject) -> bool {
        WorklistLocal::<TaggedHeapObject, 64>::pop(&raw mut (*this).on_hold, object)
    }

    #[inline]
    pub unsafe fn switch_to_context(this: *mut Self, context: usize) -> usize {
        if context == (*this).active_context {
            return context;
        }
        Self::switch_to_context_slow(this, context)
    }

    #[inline]
    pub unsafe fn switch_to_context_impl(
        this: *mut Self,
        context: usize,
        worklist: *mut WorklistLocal<TaggedHeapObject, 64>,
    ) {
        (*this).active = worklist;
        (*this).active_context = context;
    }

    /// Publishes CppHeap objects.
    #[inline]
    pub unsafe fn publish_cpp_heap_objects(this: *mut Self) {
        if !(*this).cpp_marking_state.to_bool() {
            return;
        }
        CppMarkingState::publish((*this).cpp_marking_state.arrow());
    }
}

impl MarkingWorklists {
    pub unsafe fn clear(this: *mut Self) {
        Worklist::<TaggedHeapObject, 64>::clear(&raw mut (*this).default);
        Worklist::<TaggedHeapObject, 64>::clear(&raw mut (*this).on_hold);
        Worklist::<TaggedHeapObject, 64>::clear(&raw mut (*this).other);
        for cw in rt::each(
            VectorContextWorklistPair::begin(&raw mut (*this).context_worklists).__i,
            VectorContextWorklistPair::end(&raw mut (*this).context_worklists).__i,
        ) {
            Worklist::<TaggedHeapObject, 64>::clear((*cw).worklist.arrow());
        }
        Self::release_context_worklists(this);
    }

    pub unsafe fn print(this: *mut Self) {
        Self::print_worklist(c"default".as_ptr(), &raw mut (*this).default);
        Self::print_worklist(c"on_hold".as_ptr(), &raw mut (*this).on_hold);
        if Self::is_per_context_mode(this) {
            Self::print_worklist(c"other".as_ptr(), &raw mut (*this).other);
            for_each_ptr___wrap_iter_2::<ContextWorklistPair, MarkingWorklistsPrintClosure>(
                VectorContextWorklistPair::begin(&raw mut (*this).context_worklists),
                VectorContextWorklistPair::end(&raw mut (*this).context_worklists),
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
    pub unsafe fn call(this: *const Self, context_worklist: *mut ContextWorklistPair) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"context".as_ptr(), {
                to_string_usize(t.p(), (*context_worklist).context);
                t.live()
            });
            MarkingWorklists::print_worklist(<basic_string<i8>>::c_str(t_2.live()), (*context_worklist).worklist.get());
        }
    }
}

impl Call<*mut ContextWorklistPair, ContextWorklistPair, 0, 0, ()> for MarkingWorklistsPrintClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context_worklist: *mut ContextWorklistPair) {
        MarkingWorklistsPrintClosure::call(this, context_worklist)
    }
}

impl MarkingWorklists {
    pub unsafe fn is_empty(this: *const Self) -> bool {
        if !Worklist::<TaggedHeapObject, 64>::is_empty(&raw const (*this).default) {
            return false;
        }
        if !Self::is_per_context_mode(this) {
            return true;
        }
        if !Worklist::<TaggedHeapObject, 64>::is_empty(&raw const (*this).other) {
            return false;
        }
        all_of_context_worklist_pair(
            VectorContextWorklistPair::begin_const(&raw const (*this).context_worklists),
            VectorContextWorklistPair::end_const(&raw const (*this).context_worklists),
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
    pub unsafe fn call(this: *const Self, context_worklist: ContextWorklistPair) -> bool {
        Worklist::<TaggedHeapObject, 64>::is_empty(context_worklist.worklist.arrow())
    }
}

impl container_utils::Call<ContextWorklistPair, bool, ContextWorklistPair, 0, 0, 0> for MarkingWorklistsIsEmptyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context_worklist: ContextWorklistPair) -> bool {
        MarkingWorklistsIsEmptyClosure::call(this, context_worklist)
    }
}

impl MarkingWorklists {
    /// This should be invoked at the start of marking with the list of contexts
    /// that require object size accounting.
    pub unsafe fn create_context_worklists(this: *mut Self, contexts: *const VectorElementOfImplCorpusTypeAllocator) {
        if VectorElementOfImplCorpusTypeAllocator::empty(contexts) {
            return;
        }
        let num_contexts = VectorElementOfImplCorpusTypeAllocator::size(contexts);
        VectorContextWorklistPair::reserve_5(&raw mut (*this).context_worklists, num_contexts);
        UnorderedMapU32ContextHash::reserve(&raw mut (*this).worklist_by_context, num_contexts);
        let mut index: u32 = 0;
        for mut context in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin_const(contexts).__i,
            VectorElementOfImplCorpusTypeAllocator::end_const(contexts).__i,
        ) {
            VectorContextWorklistPair::push_back_move_move_6(
                &raw mut (*this).context_worklists,
                &mut rt::scoped(ContextWorklistPair {
                    context,
                    worklist: make_unique_3::<Worklist<TaggedHeapObject, 64>>(),
                })
                .0,
            );
            UnorderedMapU32ContextHash::emplace::<*mut usize, *mut u32, *mut usize, u32>(
                &raw mut (*this).worklist_by_context,
                &raw mut context,
                &mut { index },
            );
            index = index.wrapping_add(1);
        }
    }

    /// This should be invoked at the end of marking. All worklists must be
    /// empty at that point.
    pub unsafe fn release_context_worklists(this: *mut Self) {
        VectorContextWorklistPair::clear_2(&raw mut (*this).context_worklists);
        UnorderedMapU32ContextHash::clear_2(&raw mut (*this).worklist_by_context);
    }

    /// Prints the stats about the global pool of the worklist.
    pub unsafe fn print_worklist(worklist_name: *const i8, worklist: *mut Worklist<TaggedHeapObject, 64>) {}
}

impl MarkingWorklistsLocal {
    pub unsafe fn construct(
        this: *mut Self,
        global: *mut MarkingWorklists,
        mut cpp_marking_state: UniquePtrCppMarkingState,
    ) {
        let _cpp_marking_state = rt::guard(&raw mut cpp_marking_state);
        (*this).active = &raw mut (*this).default;
        (*this).default = WorklistLocal::<TaggedHeapObject, 64>::new(MarkingWorklists::default_worklist(global));
        (*this).on_hold = WorklistLocal::<TaggedHeapObject, 64>::new(MarkingWorklists::on_hold(global));
        (*this).other = WorklistLocal::<TaggedHeapObject, 64>::new(MarkingWorklists::other(global));
        (*this).active_context = Self::SHARED_CONTEXT;
        (*this).is_per_context_mode = MarkingWorklists::is_per_context_mode(global);
        (*this).context_worklists = VectorWorklistLocal::new();
        (*this).worklist_by_context = &raw const (*global).worklist_by_context;
        (*this).cpp_marking_state = UniquePtrCppMarkingState::new_move(&raw mut cpp_marking_state);
        if !(*this).is_per_context_mode {
            return;
        }
        let context_worklists = MarkingWorklists::context_worklists(global);
        VectorWorklistLocal::reserve_7(
            &raw mut (*this).context_worklists,
            VectorContextWorklistPair::size(context_worklists),
        );
        for_each_ptr___wrap_iter::<ContextWorklistPair, LocalClosure>(
            VectorContextWorklistPair::begin_const(context_worklists),
            VectorContextWorklistPair::end_const(context_worklists),
            LocalClosure { this_: this },
        );
    }
}

impl compiler::Construct<MarkingWorklists, CppMarkingState> for MarkingWorklistsLocal {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, global: *mut MarkingWorklists, cpp_marking_state: UniquePtrCppMarkingState) {
        MarkingWorklistsLocal::construct(this, global, cpp_marking_state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalClosure {
    pub this_: *mut MarkingWorklistsLocal,
}

impl LocalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, cw: ContextWorklistPair) {
        VectorWorklistLocal::emplace_back_heap_object_tagged_worklist_ref(
            &raw mut (*(*this).this_).context_worklists,
            cw.worklist.deref(),
        );
    }
}

impl builtins_array_gen::Call<ContextWorklistPair, ()> for LocalClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, cw: ContextWorklistPair) { LocalClosure::call(this, cw) }
}

impl MarkingWorklistsLocal {
    pub unsafe fn publish(this: *mut Self) {
        WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).default);
        WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).on_hold);
        WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).other);
        if (*this).is_per_context_mode {
            let mut begin = UnorderedMapU32ContextHash::begin_const((*this).worklist_by_context);
            let end = UnorderedMapU32ContextHash::end_const((*this).worklist_by_context);
            while !eq_hash_const_iterator::<usize, u32>(begin, end) {
                let entry = begin.deref();
                WorklistLocal::<TaggedHeapObject, 64>::publish(VectorWorklistLocal::index(
                    &raw mut (*this).context_worklists,
                    (*entry).second as usize,
                ));
                __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeU32Usize>>::inc(&raw mut begin);
            }
        }
        Self::publish_cpp_heap_objects(this);
    }

    pub unsafe fn is_empty(this: *mut Self) -> bool {
        // This function checks the on_hold worklist, so it works only for the main
        // thread.
        if !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty((*this).active)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(&raw const (*this).on_hold)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_global_empty((*this).active)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(&raw const (*this).on_hold)
        {
            return false;
        }
        if !(*this).is_per_context_mode {
            return true;
        }
        if !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(&raw const (*this).default)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(&raw const (*this).other)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(&raw const (*this).default)
            || !WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(&raw const (*this).other)
        {
            return false;
        }
        let mut begin = UnorderedMapU32ContextHash::begin_const((*this).worklist_by_context);
        let end = UnorderedMapU32ContextHash::end_const((*this).worklist_by_context);
        while !eq_hash_const_iterator::<usize, u32>(begin, end) {
            let entry = begin.deref();
            let worklist = VectorWorklistLocal::index(&raw mut (*this).context_worklists, (*entry).second as usize);
            if (*entry).first != (*this).active_context
                && !(WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(worklist)
                    && WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(worklist))
            {
                Self::switch_to_context_impl(this, (*entry).first, worklist);
                return false;
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeU32Usize>>::inc(&raw mut begin);
        }
        true
    }

    pub unsafe fn is_wrapper_empty(this: *const Self) -> bool {
        !(*this).cpp_marking_state.to_bool() || CppMarkingState::is_local_empty((*this).cpp_marking_state.arrow())
    }

    /// Publishes the local active marking worklist if its global worklist is
    /// empty. In the per-context marking mode it also publishes the shared
    /// worklist.
    pub unsafe fn share_work(this: *mut Self) {
        if !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(&raw const (*this).default)
            && WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(&raw const (*this).default)
        {
            WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).default);
        }
        if !(*this).is_per_context_mode {
            return;
        }
        if !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(&raw const (*this).other)
            && WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(&raw const (*this).other)
        {
            WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).other);
        }
        for_each_ptr___wrap_iter_2::<WorklistLocal<TaggedHeapObject, 64>, ShareWorkClosure>(
            VectorWorklistLocal::begin(&raw mut (*this).context_worklists),
            VectorWorklistLocal::end(&raw mut (*this).context_worklists),
            ShareWorkClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShareWorkClosure {
    pub _empty: u8,
}

impl ShareWorkClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, worklist: *mut WorklistLocal<TaggedHeapObject, 64>) {
        if !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(worklist)
            && WorklistLocal::<TaggedHeapObject, 64>::is_global_empty(worklist)
        {
            WorklistLocal::<TaggedHeapObject, 64>::publish(worklist);
        }
    }
}

impl Call<*mut WorklistLocal<TaggedHeapObject, 64>, WorklistLocal<TaggedHeapObject, 64>, 0, 0, ()>
    for ShareWorkClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, worklist: *mut WorklistLocal<TaggedHeapObject, 64>) {
        ShareWorkClosure::call(this, worklist)
    }
}

impl MarkingWorklistsLocal {
    /// Publishes the local active marking worklist. Assume per-context marking
    /// mode is not used.
    pub unsafe fn publish_work(this: *mut Self) {
        WorklistLocal::<TaggedHeapObject, 64>::publish(&raw mut (*this).default);
    }

    /// Merges the on-hold worklist to the shared worklist.
    pub unsafe fn merge_on_hold(this: *mut Self) {
        WorklistLocal::<TaggedHeapObject, 64>::merge(&raw mut (*this).default, &raw mut (*this).on_hold);
    }

    pub unsafe fn pop_context(this: *mut Self, object: *mut TaggedHeapObject) -> bool {
        // As an optimization we first check only the local segments to avoid locks.
        let check_worklist_local = MarkingWorklistsLocalPopContextClosure_3 { this_: this, object };
        if MarkingWorklistsLocalPopContextClosure_3::call(
            &raw const check_worklist_local,
            Self::SHARED_CONTEXT,
            &raw mut (*this).default,
        ) || MarkingWorklistsLocalPopContextClosure_3::call(
            &raw const check_worklist_local,
            Self::OTHER_CONTEXT,
            &raw mut (*this).other,
        ) || any_of_3::<
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>,
            MarkingWorklistsLocalPopContextClosure,
            __hash_const_iterator<*mut HashNodeU32Usize>,
        >(
            UnorderedMapU32ContextHash::begin_const((*this).worklist_by_context),
            UnorderedMapU32ContextHash::end_const((*this).worklist_by_context),
            MarkingWorklistsLocalPopContextClosure { this_: this, check_worklist_local },
        ) {
            return true;
        }
        // All local segments are empty. Check global segments.
        let check_worklist_global = MarkingWorklistsLocalPopContextClosure_4 { this_: this, object };
        if MarkingWorklistsLocalPopContextClosure_4::call(
            &raw const check_worklist_global,
            Self::SHARED_CONTEXT,
            &raw mut (*this).default,
        ) || MarkingWorklistsLocalPopContextClosure_4::call(
            &raw const check_worklist_global,
            Self::OTHER_CONTEXT,
            &raw mut (*this).other,
        ) || any_of_3::<
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>,
            MarkingWorklistsLocalPopContextClosure_2,
            __hash_const_iterator<*mut HashNodeU32Usize>,
        >(
            UnorderedMapU32ContextHash::begin_const((*this).worklist_by_context),
            UnorderedMapU32ContextHash::end_const((*this).worklist_by_context),
            MarkingWorklistsLocalPopContextClosure_2 { this_: this, check_worklist_global },
        ) {
            return true;
        }
        // All worklists are empty. Switch to the default shared worklist.
        Self::switch_to_context(this, Self::SHARED_CONTEXT);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_3 {
    pub this_: *mut MarkingWorklistsLocal,
    pub object: *mut TaggedHeapObject,
}

impl MarkingWorklistsLocalPopContextClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: usize, worklist: *mut WorklistLocal<TaggedHeapObject, 64>) -> bool {
        if context != (*(*this).this_).active_context
            && !WorklistLocal::<TaggedHeapObject, 64>::is_local_empty(worklist)
        {
            MarkingWorklistsLocal::switch_to_context_impl((*this).this_, context, worklist);
            let res = WorklistLocal::<TaggedHeapObject, 64>::pop((*(*this).this_).active, (*this).object);
            return res;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure {
    pub this_: *mut MarkingWorklistsLocal,
    pub check_worklist_local: MarkingWorklistsLocalPopContextClosure_3,
}

impl MarkingWorklistsLocalPopContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklistsLocalPopContextClosure_3::call(
            &raw const (*this).check_worklist_local,
            entry.first,
            VectorWorklistLocal::index(&raw mut (*(*this).this_).context_worklists, entry.second as usize),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_4 {
    pub this_: *mut MarkingWorklistsLocal,
    pub object: *mut TaggedHeapObject,
}

impl MarkingWorklistsLocalPopContextClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: usize, worklist: *mut WorklistLocal<TaggedHeapObject, 64>) -> bool {
        if context != (*(*this).this_).active_context
            && WorklistLocal::<TaggedHeapObject, 64>::pop(worklist, (*this).object)
        {
            MarkingWorklistsLocal::switch_to_context_impl((*this).this_, context, worklist);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistsLocalPopContextClosure_2 {
    pub this_: *mut MarkingWorklistsLocal,
    pub check_worklist_global: MarkingWorklistsLocalPopContextClosure_4,
}

impl MarkingWorklistsLocalPopContextClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklistsLocalPopContextClosure_4::call(
            &raw const (*this).check_worklist_global,
            entry.first,
            VectorWorklistLocal::index(&raw mut (*(*this).this_).context_worklists, entry.second as usize),
        )
    }
}

impl container_utils::Call<pair<usize, u32>, bool, pair<usize, u32>, 0, 0, 0>
    for MarkingWorklistsLocalPopContextClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklistsLocalPopContextClosure::call(this, entry)
    }
}

impl container_utils::Call<pair<usize, u32>, bool, pair<usize, u32>, 0, 0, 0>
    for MarkingWorklistsLocalPopContextClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklistsLocalPopContextClosure_2::call(this, entry)
    }
}

impl MarkingWorklistsLocal {
    pub unsafe fn switch_to_context_slow(this: *mut Self, context: usize) -> usize {
        let mut it = __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeU32Usize>>::new();
        if context == Self::SHARED_CONTEXT || {
            it = UnorderedMapU32ContextHash::find_const((*this).worklist_by_context, &raw const context);
            let p = &raw mut it as *const __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>;
            let a = UnorderedMapU32ContextHash::end_const((*this).worklist_by_context);
            eq_hash_const_iterator::<usize, u32>(*p, a)
        } {
            // The context passed is not an actual context:
            // - Shared context that should use the explicit worklist.
            // - This context was created during marking and should use the other
            // bucket.
            if context == Self::SHARED_CONTEXT {
                Self::switch_to_context_impl(this, Self::SHARED_CONTEXT, &raw mut (*this).default);
            } else {
                Self::switch_to_context_impl(this, Self::OTHER_CONTEXT, &raw mut (*this).other);
            }
        } else {
            Self::switch_to_context_impl(
                this,
                context,
                VectorWorklistLocal::index(&raw mut (*this).context_worklists, (*it.arrow()).second as usize),
            );
        }
        (*this).active_context
    }

    pub unsafe fn switch_to_shared_for_testing(this: *mut Self) -> usize {
        Self::switch_to_context(this, Self::SHARED_CONTEXT)
    }
}
