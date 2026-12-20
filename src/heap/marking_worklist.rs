// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-worklist-inl.h, src/heap/marking-worklist.cc, src/heap/marking-worklist.h

use crate::lib::__algorithm::any_of::{any_of_64c7, any_of_ab5a};
use crate::lib::__functional::hash::__Cr___hash_impl_caa6d;
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_e3c2};
use crate::lib::__memory::unique_ptr::{make_unique, unique_ptr_CppMarkingState, unique_ptr_Worklist_Tagged_HeapObject_64};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_ContextWorklistPair, vector_ElementOfImplCorpusType, vector_Local};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator, unordered_map_usize_u32_ContextHash};
use crate::src::copies::lib::__algorithm::all_of::all_of_8230;
use crate::src::copies::lib::__algorithm::for_each::{for_each_143e, for_each___wrap_iter_Local_ptr_Lambda, for_each_dc94};
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl MarkingWorklists_Local {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn Push(this: *mut Self, object: Tagged_HeapObject) {
        Worklist_Local::<Tagged_HeapObject, 64>::Push((*this).active_, object);
    }

    #[inline]
    pub unsafe fn Pop(this: *mut Self, object: *mut Tagged_HeapObject) -> bool {
        if Worklist_Local::<Tagged_HeapObject, 64>::Pop((*this).active_, object) {
            return true;
        }
        if !(*this).is_per_context_mode_ {
            return false;
        }
        // The active worklist is empty. Find any other non-empty worklist and
        // switch the active worklist to it.
        Self::PopContext(this, object)
    }

    #[inline]
    pub unsafe fn PushOnHold(this: *mut Self, object: Tagged_HeapObject) {
        Worklist_Local::<Tagged_HeapObject, 64>::Push(&raw mut (*this).on_hold_, object);
    }

    #[inline]
    pub unsafe fn PopOnHold(this: *mut Self, object: *mut Tagged_HeapObject) -> bool {
        Worklist_Local::<Tagged_HeapObject, 64>::Pop(&raw mut (*this).on_hold_, object)
    }

    #[inline]
    pub unsafe fn SwitchToContext(this: *mut Self, context: usize) -> usize {
        if context == (*this).active_context_ {
            return context;
        }
        Self::SwitchToContextSlow(this, context)
    }

    #[inline]
    pub unsafe fn SwitchToContextImpl(
        this: *mut Self,
        context: usize,
        worklist: *mut Worklist_Local<Tagged_HeapObject, 64>,
    ) {
        (*this).active_ = worklist;
        (*this).active_context_ = context;
    }

    /// Publishes CppHeap objects.
    #[inline]
    pub unsafe fn PublishCppHeapObjects(this: *mut Self) {
        if !(*this).cpp_marking_state_.to_bool() {
            return;
        }
        CppMarkingState::Publish((*this).cpp_marking_state_.op_arrow());
    }
}

impl MarkingWorklists {
    pub unsafe fn Clear(this: *mut Self) {
        Worklist::<Tagged_HeapObject, 64>::Clear(&raw mut (*this).default_);
        Worklist::<Tagged_HeapObject, 64>::Clear(&raw mut (*this).on_hold_);
        Worklist::<Tagged_HeapObject, 64>::Clear(&raw mut (*this).other_);
        for cw in rt::each(
            vector_ContextWorklistPair::begin(&raw mut (*this).context_worklists_).__i_,
            vector_ContextWorklistPair::end(&raw mut (*this).context_worklists_).__i_,
        ) {
            Worklist::<Tagged_HeapObject, 64>::Clear((*cw).worklist.op_arrow());
        }
        Self::ReleaseContextWorklists(this);
    }

    pub unsafe fn Print(this: *mut Self) {
        Self::PrintWorklist(c"default".as_ptr(), &raw mut (*this).default_);
        Self::PrintWorklist(c"on_hold".as_ptr(), &raw mut (*this).on_hold_);
        if Self::IsPerContextMode(this) {
            Self::PrintWorklist(c"other".as_ptr(), &raw mut (*this).other_);
            for_each_dc94(
                vector_ContextWorklistPair::begin(&raw mut (*this).context_worklists_),
                vector_ContextWorklistPair::end(&raw mut (*this).context_worklists_),
                MarkingWorklists_Print_Lambda { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Print_Lambda {
    pub _empty: u8,
}

impl MarkingWorklists_Print_Lambda {
    #[inline]
    pub unsafe fn call_ContextWorklistPair(this: *const Self, context_worklist: *mut ContextWorklistPair) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"context".as_ptr(), {
                to_string_usize(t_2.p(), (*context_worklist).context);
                t_2.live()
            });
            MarkingWorklists::PrintWorklist(
                <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
                (*context_worklist).worklist.get(),
            );
        }
    }
}

impl MarkingWorklists {
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        if !Worklist::<Tagged_HeapObject, 64>::IsEmpty(&raw const (*this).default_) {
            return false;
        }
        if !Self::IsPerContextMode(this) {
            return true;
        }
        if !Worklist::<Tagged_HeapObject, 64>::IsEmpty(&raw const (*this).other_) {
            return false;
        }
        all_of_8230(
            vector_ContextWorklistPair::begin_const(&raw const (*this).context_worklists_),
            vector_ContextWorklistPair::end_const(&raw const (*this).context_worklists_),
            MarkingWorklists_IsEmpty_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_IsEmpty_Lambda {
    pub _empty: u8,
}

impl MarkingWorklists_IsEmpty_Lambda {
    #[inline]
    pub unsafe fn call_const_ContextWorklistPair(this: *const Self, context_worklist: ContextWorklistPair) -> bool {
        Worklist::<Tagged_HeapObject, 64>::IsEmpty(context_worklist.worklist.op_arrow())
    }
}

impl MarkingWorklists {
    /// This should be invoked at the start of marking with the list of contexts
    /// that require object size accounting.
    pub unsafe fn CreateContextWorklists(this: *mut Self, contexts: *const vector_ElementOfImplCorpusType) {
        if vector_ElementOfImplCorpusType::empty(contexts) {
            return;
        }
        let num_contexts = vector_ElementOfImplCorpusType::size(contexts);
        vector_ContextWorklistPair::__Cr_reserve_usize_cfaa1(&raw mut (*this).context_worklists_, num_contexts);
        unordered_map_usize_u32_ContextHash::reserve(&raw mut (*this).worklist_by_context_, num_contexts);
        let mut index: u32 = 0;
        for mut context in rt::values(
            vector_ElementOfImplCorpusType::begin_const(contexts).__i_,
            vector_ElementOfImplCorpusType::end_const(contexts).__i_,
        ) {
            vector_ContextWorklistPair::push_back_ContextWorklistPair_ref(
                &raw mut (*this).context_worklists_,
                &mut rt::scoped(ContextWorklistPair { context, worklist: make_unique::<Tagged_HeapObject, 64>() }).0,
            );
            unordered_map_usize_u32_ContextHash::emplace_usize_ref_u32(
                &raw mut (*this).worklist_by_context_,
                &raw mut context,
                &mut { index },
            );
            index = index.wrapping_add(1);
        }
    }

    /// This should be invoked at the end of marking. All worklists must be
    /// empty at that point.
    pub unsafe fn ReleaseContextWorklists(this: *mut Self) {
        vector_ContextWorklistPair::__Cr_clear_2542e(&raw mut (*this).context_worklists_);
        unordered_map_usize_u32_ContextHash::__Cr_clear_8a585(&raw mut (*this).worklist_by_context_);
    }

    /// Prints the stats about the global pool of the worklist.
    pub unsafe fn PrintWorklist(worklist_name: *const i8, worklist: *mut Worklist<Tagged_HeapObject, 64>) {}
}

impl MarkingWorklists_Local {
    pub unsafe fn ctor(
        this: *mut Self,
        global: *mut MarkingWorklists,
        mut cpp_marking_state: unique_ptr_CppMarkingState,
    ) {
        let _cpp_marking_state = rt::guard(&raw mut cpp_marking_state);
        (*this).active_ = &raw mut (*this).default_;
        (*this).default_ = Worklist_Local::<Tagged_HeapObject, 64>::new(MarkingWorklists::default_worklist(global));
        (*this).on_hold_ = Worklist_Local::<Tagged_HeapObject, 64>::new(MarkingWorklists::on_hold(global));
        (*this).other_ = Worklist_Local::<Tagged_HeapObject, 64>::new(MarkingWorklists::other(global));
        (*this).active_context_ = Self::kSharedContext;
        (*this).is_per_context_mode_ = MarkingWorklists::IsPerContextMode(global);
        (*this).context_worklists_ = vector_Local::new();
        (*this).worklist_by_context_ = &raw const (*global).worklist_by_context_;
        (*this).cpp_marking_state_ = unique_ptr_CppMarkingState::new(&raw mut cpp_marking_state);
        if !(*this).is_per_context_mode_ {
            return;
        }
        let context_worklists = MarkingWorklists::context_worklists(global);
        vector_Local::__Cr_reserve_usize_3d412(
            &raw mut (*this).context_worklists_,
            vector_ContextWorklistPair::size(context_worklists),
        );
        for_each_143e(
            vector_ContextWorklistPair::begin_const(context_worklists),
            vector_ContextWorklistPair::end_const(context_worklists),
            MarkingWorklists_Local_ctor_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_ctor_Lambda {
    pub this_: *mut MarkingWorklists_Local,
}

impl MarkingWorklists_Local_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, cw: ContextWorklistPair) {
        vector_Local::emplace_back_69a8(&raw mut (*(*this).this_).context_worklists_, cw.worklist.op_deref());
    }
}

impl MarkingWorklists_Local {
    pub unsafe fn Publish(this: *mut Self) {
        Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).default_);
        Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).on_hold_);
        Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).other_);
        if (*this).is_per_context_mode_ {
            let mut begin_1 = unordered_map_usize_u32_ContextHash::begin_const((*this).worklist_by_context_);
            let end_1 = unordered_map_usize_u32_ContextHash::end_const((*this).worklist_by_context_);
            while !__Cr_op_eq_T_T_7a4cb::<usize, u32>(begin_1, end_1) {
                let entry = begin_1.op_deref();
                Worklist_Local::<Tagged_HeapObject, 64>::Publish(vector_Local::op_index(
                    &raw mut (*this).context_worklists_,
                    (*entry).second as usize,
                ));
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::op_inc(&raw mut begin_1);
            }
        }
        Self::PublishCppHeapObjects(this);
    }

    pub unsafe fn IsEmpty(this: *mut Self) -> bool {
        // This function checks the on_hold_ worklist, so it works only for the main
        // thread.
        if !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty((*this).active_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(&raw const (*this).on_hold_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty((*this).active_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(&raw const (*this).on_hold_)
        {
            return false;
        }
        if !(*this).is_per_context_mode_ {
            return true;
        }
        if !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(&raw const (*this).default_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(&raw const (*this).other_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(&raw const (*this).default_)
            || !Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(&raw const (*this).other_)
        {
            return false;
        }
        let mut begin_1 = unordered_map_usize_u32_ContextHash::begin_const((*this).worklist_by_context_);
        let end_1 = unordered_map_usize_u32_ContextHash::end_const((*this).worklist_by_context_);
        while !__Cr_op_eq_T_T_7a4cb::<usize, u32>(begin_1, end_1) {
            let entry = begin_1.op_deref();
            let worklist = vector_Local::op_index(&raw mut (*this).context_worklists_, (*entry).second as usize);
            if (*entry).first != (*this).active_context_
                && !(Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(worklist)
                    && Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(worklist))
            {
                Self::SwitchToContextImpl(this, (*entry).first, worklist);
                return false;
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::op_inc(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn IsWrapperEmpty(this: *const Self) -> bool {
        !(*this).cpp_marking_state_.to_bool() || CppMarkingState::IsLocalEmpty((*this).cpp_marking_state_.op_arrow())
    }

    /// Publishes the local active marking worklist if its global worklist is
    /// empty. In the per-context marking mode it also publishes the shared
    /// worklist.
    pub unsafe fn ShareWork(this: *mut Self) {
        if !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(&raw const (*this).default_)
            && Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(&raw const (*this).default_)
        {
            Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).default_);
        }
        if !(*this).is_per_context_mode_ {
            return;
        }
        if !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(&raw const (*this).other_)
            && Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(&raw const (*this).other_)
        {
            Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).other_);
        }
        for_each___wrap_iter_Local_ptr_Lambda(
            vector_Local::begin(&raw mut (*this).context_worklists_),
            vector_Local::end(&raw mut (*this).context_worklists_),
            MarkingWorklists_Local_ShareWork_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_ShareWork_Lambda {
    pub _empty: u8,
}

impl MarkingWorklists_Local_ShareWork_Lambda {
    #[inline]
    pub unsafe fn call_Local(this: *const Self, worklist: *mut Worklist_Local<Tagged_HeapObject, 64>) {
        if !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(worklist)
            && Worklist_Local::<Tagged_HeapObject, 64>::IsGlobalEmpty(worklist)
        {
            Worklist_Local::<Tagged_HeapObject, 64>::Publish(worklist);
        }
    }
}

impl MarkingWorklists_Local {
    /// Publishes the local active marking worklist. Assume per-context marking
    /// mode is not used.
    pub unsafe fn PublishWork(this: *mut Self) {
        Worklist_Local::<Tagged_HeapObject, 64>::Publish(&raw mut (*this).default_);
    }

    /// Merges the on-hold worklist to the shared worklist.
    pub unsafe fn MergeOnHold(this: *mut Self) {
        Worklist_Local::<Tagged_HeapObject, 64>::Merge(&raw mut (*this).default_, &raw mut (*this).on_hold_);
    }

    pub unsafe fn PopContext(this: *mut Self, object: *mut Tagged_HeapObject) -> bool {
        // As an optimization we first check only the local segments to avoid locks.
        let check_worklist_local = MarkingWorklists_Local_PopContext_Lambda_215 { this_: this, object };
        if MarkingWorklists_Local_PopContext_Lambda_215::call(
            &raw const check_worklist_local,
            Self::kSharedContext,
            &raw mut (*this).default_,
        ) || MarkingWorklists_Local_PopContext_Lambda_215::call(
            &raw const check_worklist_local,
            Self::kOtherContext,
            &raw mut (*this).other_,
        ) || any_of_ab5a(
            unordered_map_usize_u32_ContextHash::begin_const((*this).worklist_by_context_),
            unordered_map_usize_u32_ContextHash::end_const((*this).worklist_by_context_),
            MarkingWorklists_Local_PopContext_Lambda_228 { this_: this, check_worklist_local },
        ) {
            return true;
        }
        // All local segments are empty. Check global segments.
        let check_worklist_global = MarkingWorklists_Local_PopContext_Lambda_236 { this_: this, object };
        if MarkingWorklists_Local_PopContext_Lambda_236::call(
            &raw const check_worklist_global,
            Self::kSharedContext,
            &raw mut (*this).default_,
        ) || MarkingWorklists_Local_PopContext_Lambda_236::call(
            &raw const check_worklist_global,
            Self::kOtherContext,
            &raw mut (*this).other_,
        ) || any_of_64c7(
            unordered_map_usize_u32_ContextHash::begin_const((*this).worklist_by_context_),
            unordered_map_usize_u32_ContextHash::end_const((*this).worklist_by_context_),
            MarkingWorklists_Local_PopContext_Lambda_246 { this_: this, check_worklist_global },
        ) {
            return true;
        }
        // All worklists are empty. Switch to the default shared worklist.
        Self::SwitchToContext(this, Self::kSharedContext);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_PopContext_Lambda_215 {
    pub this_: *mut MarkingWorklists_Local,
    pub object: *mut Tagged_HeapObject,
}

impl MarkingWorklists_Local_PopContext_Lambda_215 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: usize,
        worklist: *mut Worklist_Local<Tagged_HeapObject, 64>,
    ) -> bool {
        if context != (*(*this).this_).active_context_
            && !Worklist_Local::<Tagged_HeapObject, 64>::IsLocalEmpty(worklist)
        {
            MarkingWorklists_Local::SwitchToContextImpl((*this).this_, context, worklist);
            let res = Worklist_Local::<Tagged_HeapObject, 64>::Pop((*(*this).this_).active_, (*this).object);
            return res;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_PopContext_Lambda_228 {
    pub this_: *mut MarkingWorklists_Local,
    pub check_worklist_local: MarkingWorklists_Local_PopContext_Lambda_215,
}

impl MarkingWorklists_Local_PopContext_Lambda_228 {
    #[inline]
    pub unsafe fn call_const_pair_const_usize_u32(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklists_Local_PopContext_Lambda_215::call(
            &raw const (*this).check_worklist_local,
            entry.first,
            vector_Local::op_index(&raw mut (*(*this).this_).context_worklists_, entry.second as usize),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_PopContext_Lambda_236 {
    pub this_: *mut MarkingWorklists_Local,
    pub object: *mut Tagged_HeapObject,
}

impl MarkingWorklists_Local_PopContext_Lambda_236 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: usize,
        worklist: *mut Worklist_Local<Tagged_HeapObject, 64>,
    ) -> bool {
        if context != (*(*this).this_).active_context_
            && Worklist_Local::<Tagged_HeapObject, 64>::Pop(worklist, (*this).object)
        {
            MarkingWorklists_Local::SwitchToContextImpl((*this).this_, context, worklist);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local_PopContext_Lambda_246 {
    pub this_: *mut MarkingWorklists_Local,
    pub check_worklist_global: MarkingWorklists_Local_PopContext_Lambda_236,
}

impl MarkingWorklists_Local_PopContext_Lambda_246 {
    #[inline]
    pub unsafe fn call_const_pair_const_usize_u32(this: *const Self, entry: pair<usize, u32>) -> bool {
        MarkingWorklists_Local_PopContext_Lambda_236::call(
            &raw const (*this).check_worklist_global,
            entry.first,
            vector_Local::op_index(&raw mut (*(*this).this_).context_worklists_, entry.second as usize),
        )
    }
}

impl MarkingWorklists_Local {
    pub unsafe fn SwitchToContextSlow(this: *mut Self, context: usize) -> usize {
        let mut it = __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e3c2>>::new();
        if context == Self::kSharedContext || {
            it = unordered_map_usize_u32_ContextHash::__Cr_find_usize_ref_const_1cfee(
                (*this).worklist_by_context_,
                &raw const context,
            );
            let p_1 = &raw mut it as *const __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>;
            let a_2 = unordered_map_usize_u32_ContextHash::end_const((*this).worklist_by_context_);
            __Cr_op_eq_T_T_7a4cb::<usize, u32>(*p_1, a_2)
        } {
            // The context passed is not an actual context:
            // - Shared context that should use the explicit worklist.
            // - This context was created during marking and should use the other
            // bucket.
            if context == Self::kSharedContext {
                Self::SwitchToContextImpl(this, Self::kSharedContext, &raw mut (*this).default_);
            } else {
                Self::SwitchToContextImpl(this, Self::kOtherContext, &raw mut (*this).other_);
            }
        } else {
            Self::SwitchToContextImpl(
                this,
                context,
                vector_Local::op_index(&raw mut (*this).context_worklists_, (*it.op_arrow()).second as usize),
            );
        }
        (*this).active_context_
    }

    pub unsafe fn SwitchToSharedForTesting(this: *mut Self) -> usize {
        Self::SwitchToContext(this, Self::kSharedContext)
    }
}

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
    pub worklist: unique_ptr_Worklist_Tagged_HeapObject_64,
}

impl rt::Destroy for ContextWorklistPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextWorklistPair) { ContextWorklistPair::dtor(this) }
}

impl ContextWorklistPair {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            context: (*p1).context,
            worklist: unique_ptr_Worklist_Tagged_HeapObject_64::new(&raw mut (*p1).worklist),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Worklist_Tagged_HeapObject_64::__Cr_dtor_c1ecd(&raw mut (*this).worklist);
    }
}

/// A helper class that owns all global marking worklists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists {
    /// Worklist used for most objects.
    pub default_: Worklist<Tagged_HeapObject, 64>,
    /// Concurrent marking uses this worklist to bail out of marking objects
    /// in new space's linear allocation area. Used to avoid black allocation
    /// for new space. This allow the compiler to remove write barriers
    /// for freshly allocatd objects.
    pub on_hold_: Worklist<Tagged_HeapObject, 64>,
    /// Worklist used for objects that are attributed to contexts that are
    /// not being measured.
    pub other_: Worklist<Tagged_HeapObject, 64>,
    /// Per-context worklists. Objects are in the `default_` worklist by default.
    pub context_worklists_: vector_ContextWorklistPair,
    pub worklist_by_context_: unordered_map_usize_u32_ContextHash,
}

impl rt::Destroy for MarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists) { MarkingWorklists::dtor(this) }
}

impl MarkingWorklists {
    /// Fake addresses of special contexts used for per-context accounting.
    /// - kSharedContext is for objects that are not attributed to any context.
    /// - kOtherContext is for objects that are attributed to contexts that are
    ///   not being measured.
    pub const kSharedContext: usize = 0;

    pub const kOtherContext: usize = 8;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Worklist::<Tagged_HeapObject, 64>::ctor(&raw mut (*this).default_);
        Worklist::<Tagged_HeapObject, 64>::ctor(&raw mut (*this).on_hold_);
        Worklist::<Tagged_HeapObject, 64>::ctor(&raw mut (*this).other_);
        (*this).context_worklists_ = vector_ContextWorklistPair::new();
        (*this).worklist_by_context_ = unordered_map_usize_u32_ContextHash::new();
    }

    /// Worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_u32_ContextHash::__Cr_dtor_0fbf7(&raw mut (*this).worklist_by_context_);
        vector_ContextWorklistPair::__Cr_dtor_2bc2c(&raw mut (*this).context_worklists_);
        Worklist::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).other_);
        Worklist::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).on_hold_);
        Worklist::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).default_);
    }

    #[inline]
    pub unsafe fn default_worklist(this: *mut Self) -> *mut Worklist<Tagged_HeapObject, 64> {
        &raw mut (*this).default_
    }

    #[inline]
    pub unsafe fn on_hold(this: *mut Self) -> *mut Worklist<Tagged_HeapObject, 64> { &raw mut (*this).on_hold_ }

    #[inline]
    pub unsafe fn other(this: *mut Self) -> *mut Worklist<Tagged_HeapObject, 64> { &raw mut (*this).other_ }

    /// A list of (context, worklist) pairs that was set up at the start of
    /// marking by CreateContextWorklists.
    #[inline]
    pub unsafe fn context_worklists(this: *const Self) -> *const vector_ContextWorklistPair {
        &raw const (*this).context_worklists_
    }

    #[inline]
    pub unsafe fn IsPerContextMode(this: *const Self) -> bool {
        !vector_ContextWorklistPair::empty(&raw const (*this).context_worklists_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_ContextHash {
    pub _empty: u8,
}

impl MarkingWorklists_ContextHash {
    #[inline(always)]
    pub unsafe fn call(self, context: usize) -> usize {
        __Cr___hash_impl_caa6d::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(context)
    }
}

/// A thread-local view of the marking worklists. It owns all local marking
/// worklists and keeps track of the currently active local marking worklist
/// for per-context marking. In order to avoid additional indirections for
/// pushing and popping entries, the active_ worklist is not a pointer to
/// Local but an actual instance of Local with the following invariants:
/// - active_owner == worklist_by_context_[active_context_].get()
/// - *active_owner is empty (all fields are null) because its content has
///   been moved to active_.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklists_Local {
    /// Points to either `default_`, `other_` or to a per-context worklist.
    pub active_: *mut Worklist_Local<Tagged_HeapObject, 64>,
    pub default_: Worklist_Local<Tagged_HeapObject, 64>,
    pub on_hold_: Worklist_Local<Tagged_HeapObject, 64>,
    pub other_: Worklist_Local<Tagged_HeapObject, 64>,
    pub active_context_: usize,
    pub is_per_context_mode_: bool,
    pub context_worklists_: vector_Local,
    pub worklist_by_context_: *const unordered_map_usize_u32_ContextHash,
    pub cpp_marking_state_: unique_ptr_CppMarkingState,
}

impl rt::Destroy for MarkingWorklists_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingWorklists_Local) { MarkingWorklists_Local::dtor(this) }
}

impl MarkingWorklists_Local {
    pub const kSharedContext: usize = MarkingWorklists::kSharedContext;

    pub const kOtherContext: usize = MarkingWorklists::kOtherContext;
}

pub static MarkingWorklists_Local_kNoCppMarkingState: rt::Const<*mut rt::c_void> = rt::Const::new(rt::zeroed());

impl MarkingWorklists_Local {
    /// Local worklists implicitly check for emptiness on destruction.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CppMarkingState::__Cr_dtor_0a9bb(&raw mut (*this).cpp_marking_state_);
        vector_Local::__Cr_dtor_9086b(&raw mut (*this).context_worklists_);
        Worklist_Local::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).other_);
        Worklist_Local::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).on_hold_);
        Worklist_Local::<Tagged_HeapObject, 64>::dtor(&raw mut (*this).default_);
    }

    /// Returns the context of the active worklist.
    #[inline]
    pub unsafe fn Context(this: *const Self) -> usize { (*this).active_context_ }

    #[inline]
    pub unsafe fn IsPerContextMode(this: *const Self) -> bool { (*this).is_per_context_mode_ }

    #[inline]
    pub unsafe fn cpp_marking_state(this: *const Self) -> *mut CppMarkingState { (*this).cpp_marking_state_.get() }
}
