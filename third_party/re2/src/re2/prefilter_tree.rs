// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter_tree.cc, third_party/re2/src/re2/prefilter_tree.h

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl};
use crate::lib::__algorithm::sort::sort___wrap_iter_i32_ptr;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__math::logarithms::log_usize_0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{
    __Cr_vector_Entry_53c04, vector_Prefilter_ptr, vector_i32, vector_pair_usize_i32, vector_string,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_19611;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_i32_ptr_i32;
use crate::test_::unittests::copies::lib::__algorithm::stable_sort::stable_sort___wrap_iter_pair_usize_i32_ptr;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_i32;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::op_ne;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_Prefilter_ptr_6b8e;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_dc7d, raw_hash_set_dc7d_const_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::re2::src::re2::prefilter::{Prefilter, op_eq};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray, SparseArray_IndexValue};

pub const ExtraDebug: bool = false;

impl PrefilterTree {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).entries_ = __Cr_vector_Entry_53c04::new();
        (*this).unfiltered_ = vector_i32::new();
        (*this).prefilter_vec_ = vector_Prefilter_ptr::new();
        (*this).atom_index_to_id_ = vector_i32::new();
        (*this).compiled_ = false;
        (*this).min_atom_len_ = 3;
    }

    pub unsafe fn ctor_i32(this: *mut Self, min_atom_len: i32) {
        (*this).entries_ = __Cr_vector_Entry_53c04::new();
        (*this).unfiltered_ = vector_i32::new();
        (*this).prefilter_vec_ = vector_Prefilter_ptr::new();
        (*this).atom_index_to_id_ = vector_i32::new();
        (*this).compiled_ = false;
        (*this).min_atom_len_ = min_atom_len;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_) {
            let p_1 = *vector_Prefilter_ptr::op_index(&raw mut (*this).prefilter_vec_, i);
            if !p_1.is_null() {
                Prefilter::dtor(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            i = i.wrapping_add(1);
        }
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).atom_index_to_id_);
        vector_Prefilter_ptr::__Cr_dtor_6810b(&raw mut (*this).prefilter_vec_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).unfiltered_);
        __Cr_vector_Entry_53c04::__Cr_dtor_29c4d(&raw mut (*this).entries_);
    }

    /// Adds the prefilter for the next regexp. Note that we assume that
    /// Add called sequentially for all regexps. All Add calls
    /// must precede Compile.
    pub unsafe fn Add(this: *mut Self, mut prefilter: *mut Prefilter) {
        if (*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    41,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<26>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Add called after Compile.".as_ptr() as *const [i8; 26],
                ));
            }
            return;
        }
        if !prefilter.is_null() && !Self::KeepNode(this, prefilter) {
            if !prefilter.is_null() {
                Prefilter::dtor(prefilter);
                rt::operator_delete(prefilter as *mut rt::c_void);
            }
            prefilter = std::ptr::null_mut::<Prefilter>();
        }
        vector_Prefilter_ptr::__Cr_push_back_T_7444b(&raw mut (*this).prefilter_vec_, prefilter);
    }

    /// The Compile returns a vector of string in atom_vec.
    /// Call this after all the prefilters are added through Add.
    /// No calls to Add after Compile are allowed.
    /// The caller should use the returned set of strings to do string matching.
    /// Each time a string matches, the corresponding index then has to be
    /// and passed to RegexpsGivenStrings below.
    pub unsafe fn Compile(this: *mut Self, atom_vec: *mut vector_string) {
        if (*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    54,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Compile called already.".as_ptr() as *const [i8; 24],
                ));
            }
            return;
        }
        // Some legacy users of PrefilterTree call Compile() before
        // adding any regexps and expect Compile() to have no effect.
        if vector_Prefilter_ptr::empty(&raw const (*this).prefilter_vec_) {
            return;
        }
        (*this).compiled_ = true;
        let mut nodes = flat_hash_set_Prefilter_ptr_6b8e::absl_new_510c9();
        let _nodes = rt::guard(&raw mut nodes);
        Self::AssignUniqueIds(this, &raw mut nodes, atom_vec);
        if ExtraDebug {
            Self::PrintDebugInfo(this, &raw mut nodes);
        }
    }

    /// Returns the prefilter node that has the same atom/subs as this
    /// node. For the canonical node, returns node. Assumes that the
    /// children of node have already been assigned unique ids.
    pub unsafe fn CanonicalNode(
        this: *mut Self,
        nodes: *mut flat_hash_set_Prefilter_ptr_6b8e,
        node: *mut Prefilter,
    ) -> *mut Prefilter {
        let iter = raw_hash_set_dc7d_const_iterator::new(raw_hash_set_dc7d::find_Prefilter_ptr(
            nodes as *mut raw_hash_set_dc7d,
            &raw const node,
        ));
        if op_ne(
            &raw const iter,
            &raw_hash_set_dc7d_const_iterator::new(raw_hash_set_dc7d::end::<*mut Prefilter>(
                nodes as *mut raw_hash_set_dc7d,
            )),
        ) {
            return *raw_hash_set_dc7d_const_iterator::op_deref(&raw const iter);
        }
        std::ptr::null_mut::<Prefilter>()
    }

    /// Returns true if the prefilter node should be kept.
    pub unsafe fn KeepNode(this: *const Self, node: *mut Prefilter) -> bool {
        if node.is_null() {
            return false;
        }
        match Prefilter::op(node) {
            Prefilter::ALL | Prefilter::NONE => false,
            Prefilter::ATOM => {
                <basic_string<i8>>::__Cr_size_const_a6eef(Prefilter::atom(node)) >= (*this).min_atom_len_ as usize
            }
            Prefilter::AND => {
                let mut j: i32 = 0;
                let subs = Prefilter::subs(node);
                let mut i: usize = 0;
                while i < vector_Prefilter_ptr::size(subs) {
                    if Self::KeepNode(this, *vector_Prefilter_ptr::op_index(subs, i)) {
                        let v_2 = j;
                        j = v_2.wrapping_add(1);
                        *vector_Prefilter_ptr::op_index(subs, v_2 as usize) = *vector_Prefilter_ptr::op_index(subs, i);
                    } else {
                        let p_3 = *vector_Prefilter_ptr::op_index(subs, i);
                        if !p_3.is_null() {
                            Prefilter::dtor(p_3);
                            rt::operator_delete(p_3 as *mut rt::c_void);
                        }
                    }
                    i = i.wrapping_add(1);
                }
                vector_Prefilter_ptr::__Cr_resize_usize_7584b(subs, j as usize);
                j > 0
            }
            Prefilter::OR => {
                let mut i: usize = 0;
                while i < vector_Prefilter_ptr::size(Prefilter::subs(node)) {
                    if !Self::KeepNode(this, *vector_Prefilter_ptr::op_index(Prefilter::subs(node), i)) {
                        return false;
                    }
                    i = i.wrapping_add(1);
                }
                true
            }
            _ => {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                        86,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<28>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Unexpected op in KeepNode: ".as_ptr() as *const [i8; 28],
                        ),
                        &Prefilter::op(node),
                    ));
                }
                false
            }
        }
    }

    /// This function assigns unique ids to various parts of the
    /// prefilter, by looking at if these nodes are already in the
    /// PrefilterTree.
    pub unsafe fn AssignUniqueIds(
        this: *mut Self,
        nodes: *mut flat_hash_set_Prefilter_ptr_6b8e,
        atom_vec: *mut vector_string,
    ) {
        vector_string::__Cr_clear_1091c(atom_vec);
        // Build vector of all filter nodes, sorted topologically
        // from top to bottom in v.
        let mut v = vector_Prefilter_ptr::new();
        let _v = rt::guard(&raw mut v);
        // Add the top level nodes of each regexp prefilter.
        let mut i: usize = 0;
        while i < vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_) {
            let f = *vector_Prefilter_ptr::op_index(&raw mut (*this).prefilter_vec_, i);
            if f.is_null() {
                vector_i32::__Cr_push_back_T_780bf(&raw mut (*this).unfiltered_, i as i32);
            }
            // We push NULL also on to v, so that we maintain the
            // mapping of index==regexpid for level=0 prefilter nodes.
            vector_Prefilter_ptr::__Cr_push_back_T_7444b(&raw mut v, f);
            i = i.wrapping_add(1);
        }
        // Now add all the descendant nodes.
        let mut i: usize = 0;
        while i < vector_Prefilter_ptr::size(&raw const v) {
            'next: {
                let f = *vector_Prefilter_ptr::op_index(&raw mut v, i);
                if f.is_null() {
                    break 'next;
                }
                if Prefilter::op(f) == Prefilter::AND || Prefilter::op(f) == Prefilter::OR {
                    let subs = Prefilter::subs(f) as *const vector_Prefilter_ptr;
                    let mut j: usize = 0;
                    while j < vector_Prefilter_ptr::size(subs) {
                        vector_Prefilter_ptr::__Cr_push_back_T_7444b(
                            &raw mut v,
                            *vector_Prefilter_ptr::op_index_const(subs, j),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Identify unique nodes.
        let mut unique_id: i32 = 0;
        let mut i = (vector_Prefilter_ptr::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let mut node = *vector_Prefilter_ptr::op_index(&raw mut v, i as usize);
                if node.is_null() {
                    break 'next;
                }
                Prefilter::set_unique_id(node, -1);
                let canonical = Self::CanonicalNode(this, nodes, node);
                if canonical.is_null() {
                    // Any further nodes that have the same atom/subs
                    // will find this node as the canonical node.
                    raw_hash_set_dc7d::emplace_Prefilter_ptr_ref_0(nodes as *mut raw_hash_set_dc7d, &raw mut node);
                    if Prefilter::op(node) == Prefilter::ATOM {
                        vector_string::__Cr_push_back_string_ref_ccded(atom_vec, Prefilter::atom(node));
                        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).atom_index_to_id_, unique_id);
                    }
                    Prefilter::set_unique_id(node, {
                        let v_1 = unique_id;
                        unique_id = v_1.wrapping_add(1);
                        v_1
                    });
                } else {
                    Prefilter::set_unique_id(node, Prefilter::unique_id(canonical));
                }
            }
            i = i.wrapping_sub(1);
        }
        __Cr_vector_Entry_53c04::__Cr_resize_usize_09ebd(&raw mut (*this).entries_, unique_id as usize);
        // Fill the entries.
        let mut i = (vector_Prefilter_ptr::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *vector_Prefilter_ptr::op_index(&raw mut v, i as usize);
                if prefilter.is_null() {
                    break 'next;
                }
                if Self::CanonicalNode(this, nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = Prefilter::unique_id(prefilter);
                match Prefilter::op(prefilter) {
                    Prefilter::ATOM => {
                        (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, id as usize))
                            .propagate_up_at_count = 1;
                    }
                    Prefilter::OR | Prefilter::AND => {
                        // For each child, we append our id to the child's list of
                        // parent ids... unless we happen to have done so already.
                        // The number of appends is the number of unique children,
                        // which allows correct upward propagation from AND nodes.
                        let mut up_count: i32 = 0;
                        let mut j: usize = 0;
                        while j < vector_Prefilter_ptr::size(Prefilter::subs(prefilter)) {
                            let child_id =
                                Prefilter::unique_id(*vector_Prefilter_ptr::op_index(Prefilter::subs(prefilter), j));
                            let parents = &raw mut (*__Cr_vector_Entry_53c04::op_index(
                                &raw mut (*this).entries_,
                                child_id as usize,
                            ))
                            .parents;
                            if vector_i32::empty(parents) || *vector_i32::back(parents) != id {
                                vector_i32::__Cr_push_back_T_7444b(parents, id);
                                up_count = up_count.wrapping_add(1);
                            }
                            j = j.wrapping_add(1);
                        }
                        (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, id as usize))
                            .propagate_up_at_count =
                            if Prefilter::op(prefilter) == Prefilter::AND { up_count } else { 1 };
                    }
                    _ => {
                        {
                            rt::temp!(t_2, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_2.p(),
                                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                                181,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                                LogMessage::op_shl_i8_array_ref::<16>(
                                    LogMessage::InternalStream(t_2.live()),
                                    c"Unexpected op: ".as_ptr() as *const [i8; 16],
                                ),
                                &Prefilter::op(prefilter),
                            ));
                        }
                        return;
                    }
                }
            }
            i = i.wrapping_sub(1);
        }
        // For top level nodes, populate regexp id.
        let mut i: usize = 0;
        while i < vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_) {
            'next: {
                if (*vector_Prefilter_ptr::op_index(&raw mut (*this).prefilter_vec_, i)).is_null() {
                    break 'next;
                }
                let id = Prefilter::unique_id(Self::CanonicalNode(
                    this,
                    nodes,
                    *vector_Prefilter_ptr::op_index(&raw mut (*this).prefilter_vec_, i),
                ));
                let entry = __Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, id as usize);
                vector_i32::__Cr_push_back_T_780bf(&raw mut (*entry).regexps, i as i32);
            }
            i = i.wrapping_add(1);
        }
        // Lastly, using probability-based heuristics, we identify nodes
        // that trigger too many parents and then we try to prune edges.
        // We use logarithms below to avoid the likelihood of underflow.
        let log_num_regexps = log_usize_0(
            vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_)
                .wrapping_sub(vector_i32::size(&raw const (*this).unfiltered_)),
        );
        // Hoisted this above the loop so that we don't thrash the heap.
        let mut entries_by_num_edges = vector_pair_usize_i32::new();
        let _entries_by_num_edges = rt::guard(&raw mut entries_by_num_edges);
        let mut i = (vector_Prefilter_ptr::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *vector_Prefilter_ptr::op_index(&raw mut v, i as usize);
                // Pruning applies only to AND nodes because it "just" reduces
                // precision; applied to OR nodes, it would break correctness.
                if prefilter.is_null() || Prefilter::op(prefilter) != Prefilter::AND {
                    break 'next;
                }
                if Self::CanonicalNode(this, nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = Prefilter::unique_id(prefilter);
                // Sort the current node's children by the numbers of parents.
                vector_pair_usize_i32::__Cr_clear_b473f(&raw mut entries_by_num_edges);
                let mut j: usize = 0;
                while j < vector_Prefilter_ptr::size(Prefilter::subs(prefilter)) {
                    let child_id = Prefilter::unique_id(*vector_Prefilter_ptr::op_index(Prefilter::subs(prefilter), j));
                    let parents =
                        &raw const (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, child_id as usize))
                            .parents;
                    vector_pair_usize_i32::__Cr_emplace_back_T_T_1091_e37cb(
                        &raw mut entries_by_num_edges,
                        vector_i32::size(parents),
                        child_id,
                    );
                    j = j.wrapping_add(1);
                }
                stable_sort___wrap_iter_pair_usize_i32_ptr(
                    vector_pair_usize_i32::begin(&raw mut entries_by_num_edges),
                    vector_pair_usize_i32::end(&raw mut entries_by_num_edges),
                );
                // A running estimate of how many regexps will be triggered by
                // pruning the remaining children's edges to the current node.
                // Our nominal target is one, so the threshold is log(1) == 0;
                // pruning occurs iff the child has more than nine edges left.
                let mut log_num_triggered = log_num_regexps;
                for pair in rt::each(
                    vector_pair_usize_i32::begin(&raw mut entries_by_num_edges).__i_,
                    vector_pair_usize_i32::end(&raw mut entries_by_num_edges).__i_,
                ) {
                    let child_id = (*pair).second;
                    let parents =
                        &raw mut (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, child_id as usize))
                            .parents;
                    if log_num_triggered > 0.0 {
                        log_num_triggered += log_usize_0(vector_i32::size(parents));
                        log_num_triggered -= log_num_regexps;
                    } else if vector_i32::size(parents) > 9 {
                        let it = find___wrap_iter_i32_ptr_i32(vector_i32::begin(parents), vector_i32::end(parents), id);
                        if !__Cr_op_eq_T_T_bc68b::<i32>(it, vector_i32::end(parents)) {
                            vector_i32::__Cr_erase_T_95407(parents, __wrap_iter::<*const i32>::new_T_56(it));
                            let p_3 =
                                &raw mut (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, id as usize))
                                    .propagate_up_at_count;
                            *p_3 = (*p_3).wrapping_sub(1);
                        }
                    }
                }
            }
            i = i.wrapping_sub(1);
        }
    }

    /// Given the indices of the atoms that matched, returns the indexes
    /// of regexps that should be searched.  The matched_atoms should
    /// contain all the ids of string atoms that were found to match the
    /// content. The caller can use any string match engine to perform
    /// this function. This function is thread safe.
    /// Functions for triggering during search.
    pub unsafe fn RegexpsGivenStrings(this: *const Self, matched_atoms: *const vector_i32, regexps: *mut vector_i32) {
        vector_i32::__Cr_clear_b473f(regexps);
        if !(*this).compiled_ {
            // Some legacy users of PrefilterTree call Compile() before
            // adding any regexps and expect Compile() to have no effect.
            // This kludge is a counterpart to that kludge.
            if vector_Prefilter_ptr::empty(&raw const (*this).prefilter_vec_) {
                return;
            }
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 280);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<43>(
                    LogMessage::InternalStream(t_1.live()),
                    c"RegexpsGivenStrings called before Compile.".as_ptr() as *const [i8; 43],
                ));
            }
            let mut i: usize = 0;
            while i < vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_) {
                vector_i32::__Cr_push_back_T_780bf(regexps, i as i32);
                i = i.wrapping_add(1);
            }
        } else {
            let mut regexps_map =
                SparseArray::<i32>::new_i32(vector_Prefilter_ptr::size(&raw const (*this).prefilter_vec_) as i32);
            let _regexps_map = rt::guard(&raw mut regexps_map);
            let mut matched_atom_ids = vector_i32::new();
            let _matched_atom_ids = rt::guard(&raw mut matched_atom_ids);
            let mut j: usize = 0;
            while j < vector_i32::size(matched_atoms) {
                vector_i32::__Cr_push_back_T_7444b(
                    &raw mut matched_atom_ids,
                    *vector_i32::op_index_const(
                        &raw const (*this).atom_index_to_id_,
                        *vector_i32::op_index_const(matched_atoms, j) as usize,
                    ),
                );
                j = j.wrapping_add(1);
            }
            Self::PropagateMatch(this, &raw const matched_atom_ids, &raw mut regexps_map);
            let mut it = SparseArray::<i32>::begin(&raw mut regexps_map) as *const SparseArray_IndexValue<i32>;
            while it != SparseArray::<i32>::end(&raw mut regexps_map) as *const SparseArray_IndexValue<i32> {
                vector_i32::__Cr_push_back_T_780bf(regexps, (*it).index());
                it = it.add(1);
            }
            vector_i32::__Cr_insert_T_T_T_542_3e311(
                regexps,
                __wrap_iter::<*const i32>::new_T_56(vector_i32::end(regexps)),
                vector_i32::begin_const(&raw const (*this).unfiltered_),
                vector_i32::end_const(&raw const (*this).unfiltered_),
            );
        }
        sort___wrap_iter_i32_ptr(vector_i32::begin(regexps), vector_i32::end(regexps));
    }

    /// Given the matching atoms, find the regexps to be triggered.
    pub unsafe fn PropagateMatch(this: *const Self, atom_ids: *const vector_i32, regexps: *mut SparseArray<i32>) {
        let mut count = SparseArray::<i32>::new_i32(__Cr_vector_Entry_53c04::size(&raw const (*this).entries_) as i32);
        let _count = rt::guard(&raw mut count);
        let mut work = SparseArray::<i32>::new_i32(__Cr_vector_Entry_53c04::size(&raw const (*this).entries_) as i32);
        let _work = rt::guard(&raw mut work);
        let mut i: usize = 0;
        while i < vector_i32::size(atom_ids) {
            SparseArray::<i32>::set(&raw mut work, *vector_i32::op_index_const(atom_ids, i), &1);
            i = i.wrapping_add(1);
        }
        let mut it = SparseArray::<i32>::begin(&raw mut work) as *const SparseArray_IndexValue<i32>;
        while it != SparseArray::<i32>::end(&raw mut work) as *const SparseArray_IndexValue<i32> {
            let entry = __Cr_vector_Entry_53c04::op_index_const(&raw const (*this).entries_, (*it).index() as usize);
            // Record regexps triggered.
            let mut i: usize = 0;
            while i < vector_i32::size(&raw const (*entry).regexps) {
                SparseArray::<i32>::set(regexps, *vector_i32::op_index_const(&raw const (*entry).regexps, i), &1);
                i = i.wrapping_add(1);
            }
            let mut c: i32 = 0;
            // Pass trigger up to parents.
            for j in rt::values(
                vector_i32::begin_const(&raw const (*entry).parents).__i_,
                vector_i32::end_const(&raw const (*entry).parents).__i_,
            ) {
                let parent = __Cr_vector_Entry_53c04::op_index_const(&raw const (*this).entries_, j as usize);
                // Delay until all the children have succeeded.
                if (*parent).propagate_up_at_count > 1 {
                    if SparseArray::<i32>::has_index(&raw const count, j) {
                        c = (*SparseArray::<i32>::get_existing(&raw mut count, j)).wrapping_add(1);
                        SparseArray::<i32>::set_existing(&raw mut count, j, c);
                    } else {
                        c = 1;
                        SparseArray::<i32>::set_new(&raw mut count, j, &raw const c);
                    }
                    if c < (*parent).propagate_up_at_count {
                        continue;
                    }
                }
                // Trigger the parent.
                SparseArray::<i32>::set(&raw mut work, j, &1);
            }
            it = it.add(1);
        }
    }

    /// Print debug prefilter. Also prints unique ids associated with
    /// nodes of the prefilter of the regexp.
    /// Debugging help.
    pub unsafe fn PrintPrefilter(this: *mut Self, regexpid: i32) {
        {
            rt::temp!(t_1, LogMessage);
            rt::temp!(t_2, basic_string<i8>);
            ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 334);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::InternalStream(t_1.live()), {
                Self::DebugNodeString(
                    t_2.p(),
                    this,
                    *vector_Prefilter_ptr::op_index(&raw mut (*this).prefilter_vec_, regexpid as usize),
                );
                t_2.live()
            }));
        }
    }

    /// Used for debugging.
    pub unsafe fn PrintDebugInfo(this: *mut Self, nodes: *mut flat_hash_set_Prefilter_ptr_6b8e) {
        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 338);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                LogMessage::op_shl_i8_array_ref::<16>(
                    LogMessage::InternalStream(t_1.live()),
                    c"#Unique Atoms: ".as_ptr() as *const [i8; 16],
                ),
                vector_i32::size(&raw const (*this).atom_index_to_id_),
            ));
        }
        {
            rt::temp!(t_2, LogMessage);
            ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 339);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                LogMessage::op_shl_i8_array_ref::<16>(
                    LogMessage::InternalStream(t_2.live()),
                    c"#Unique Nodes: ".as_ptr() as *const [i8; 16],
                ),
                __Cr_vector_Entry_53c04::size(&raw const (*this).entries_),
            ));
        }
        let mut i: usize = 0;
        while i < __Cr_vector_Entry_53c04::size(&raw const (*this).entries_) {
            let parents = &raw const (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, i)).parents;
            let regexps = &raw const (*__Cr_vector_Entry_53c04::op_index(&raw mut (*this).entries_, i)).regexps;
            {
                rt::temp!(t_3, LogMessage);
                ctor_i8_ptr_i32_ErrorTag(t_3.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 344);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_i8_array_ref::<5>(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_i8_array_ref::<5>(
                                LogMessage::op_shl_usize(
                                    LogMessage::op_shl_i8_array_ref::<10>(
                                        LogMessage::InternalStream(t_3.live()),
                                        c"EntryId: ".as_ptr() as *const [i8; 10],
                                    ),
                                    i,
                                ),
                                c" N: ".as_ptr() as *const [i8; 5],
                            ),
                            vector_i32::size(parents),
                        ),
                        c" R: ".as_ptr() as *const [i8; 5],
                    ),
                    vector_i32::size(regexps),
                ));
            }
            for parent in rt::values(vector_i32::begin_const(parents).__i_, vector_i32::end_const(parents).__i_) {
                {
                    rt::temp!(t_4, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_4.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 347);
                    rt::zeroed!(Voidify)
                        .op_land_LogMessage_ref(LogMessage::op_shl_i32(LogMessage::InternalStream(t_4.live()), parent));
                }
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_5, LogMessage);
            ctor_i8_ptr_i32_ErrorTag(t_5.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 349);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<5>(
                LogMessage::InternalStream(t_5.live()),
                c"Set:".as_ptr() as *const [i8; 5],
            ));
        }
        let mut iter = raw_hash_set_dc7d_const_iterator::new(raw_hash_set_dc7d::begin(nodes as *mut raw_hash_set_dc7d));
        while op_ne(
            &raw const iter,
            &raw_hash_set_dc7d_const_iterator::new(raw_hash_set_dc7d::end::<*mut Prefilter>(
                nodes as *mut raw_hash_set_dc7d,
            )),
        ) {
            {
                rt::temp!(t_6, LogMessage);
                ctor_i8_ptr_i32_ErrorTag(t_6.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 352);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                    LogMessage::op_shl_i8_array_ref::<9>(
                        LogMessage::InternalStream(t_6.live()),
                        c"NodeId: ".as_ptr() as *const [i8; 9],
                    ),
                    Prefilter::unique_id(*raw_hash_set_dc7d_const_iterator::op_deref(&raw const iter)),
                ));
            }
            raw_hash_set_dc7d_const_iterator::op_inc(&raw mut iter);
        }
    }

    /// Recursively constructs a readable prefilter string.
    pub unsafe fn DebugNodeString(ret: *mut basic_string<i8>, this: *const Self, node: *mut Prefilter) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _node_string = rt::guard(ret);
        if Prefilter::op(node) == Prefilter::ATOM {
            <basic_string<i8>>::op_add_assign_string_ref(ret, Prefilter::atom(node));
        } else {
            // Adding the operation disambiguates AND and OR nodes.
            <basic_string<i8>>::op_add_assign_i8_ptr(
                ret,
                if Prefilter::op(node) == Prefilter::AND { c"AND".as_ptr() } else { c"OR".as_ptr() },
            );
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"(".as_ptr());
            let mut i: usize = 0;
            while i < vector_Prefilter_ptr::size(Prefilter::subs(node)) {
                if i > 0 {
                    <basic_string<i8>>::op_add_assign(ret, b',' as i8);
                }
                {
                    let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
                    let mut t_3 = rt::room!(i32);
                    rt::temp!(t_1, basic_string<i8>);
                    StrFormat_i32(
                        t_1.p(),
                        {
                            t_2 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"%d".as_ptr());
                            &raw const t_2
                        },
                        {
                            t_3 = Prefilter::unique_id(*vector_Prefilter_ptr::op_index(Prefilter::subs(node), i));
                            &raw const t_3
                        },
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
                }
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c":".as_ptr());
                {
                    rt::temp!(t_4, basic_string<i8>);
                    Self::DebugNodeString(t_4.p(), this, *vector_Prefilter_ptr::op_index(Prefilter::subs(node), i));
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_4.live());
                }
                i = i.wrapping_add(1);
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c")".as_ptr());
        }
        core::mem::forget(_node_string);
    }
}

// The PrefilterTree class is used to form an AND-OR tree of strings
// that would trigger each regexp. The 'prefilter' of each regexp is
// added to PrefilterTree, and then PrefilterTree is used to find all
// the unique strings across the prefilters. During search, by using
// matches from a string matching engine, PrefilterTree deduces the
// set of regexps that are to be triggered. The 'string matching
// engine' itself is outside of this class, and the caller can use any
// favorite engine. PrefilterTree provides a set of strings (called
// atoms) that the user of this class should use to do the string
// matching.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterTree {
    /// These are all the nodes formed by Compile. Essentially, there is
    /// one node for each unique atom and each unique AND/OR node.
    pub entries_: __Cr_vector_Entry_53c04,
    /// indices of regexps that always pass through the filter (since we
    /// found no required literals in these regexps).
    pub unfiltered_: vector_i32,
    /// vector of Prefilter for all regexps.
    pub prefilter_vec_: vector_Prefilter_ptr,
    /// Atom index in returned strings to entry id mapping.
    pub atom_index_to_id_: vector_i32,
    /// Has the prefilter tree been compiled.
    pub compiled_: bool,
    /// Strings less than this length are not stored as atoms.
    pub min_atom_len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterTree_PrefilterHash {
    pub _empty: u8,
}

impl PrefilterTree_PrefilterHash {
    #[inline]
    pub unsafe fn call(self, a: *const Prefilter) -> usize {
        HashImpl::<Prefilter> { _empty: 0, _of: std::marker::PhantomData }.call_Prefilter_ref(a)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterTree_PrefilterEqual {
    pub _empty: u8,
}

impl PrefilterTree_PrefilterEqual {
    #[inline]
    pub unsafe fn call(self, a: *const Prefilter, b: *const Prefilter) -> bool { op_eq(a, b) }
}

/// Each unique node has a corresponding Entry that helps in
/// passing the matching trigger information along the tree.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterTree_Entry {
    /// How many children should match before this node triggers the
    /// parent. For an atom and an OR node, this is 1 and for an AND
    /// node, it is the number of unique children.
    pub propagate_up_at_count: i32,
    /// When this node is ready to trigger the parent, what are the indices
    /// of the parent nodes to trigger. The reason there may be more than
    /// one is because of sharing. For example (abc | def) and (xyz | def)
    /// are two different nodes, but they share the atom 'def'. So when
    /// 'def' matches, it triggers two parents, corresponding to the two
    /// different OR nodes.
    pub parents: vector_i32,
    /// When this node is ready to trigger the parent, what are the
    /// regexps that are triggered.
    pub regexps: vector_i32,
}

impl PrefilterTree_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { propagate_up_at_count: 0, parents: vector_i32::new(), regexps: vector_i32::new() }
    }

    #[inline]
    pub unsafe fn new_Entry_ref(p1: *mut Self) -> Self {
        Self {
            propagate_up_at_count: (*p1).propagate_up_at_count,
            parents: vector_i32::__Cr_new_T_8c437(&raw mut (*p1).parents),
            regexps: vector_i32::__Cr_new_T_8c437(&raw mut (*p1).regexps),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).regexps);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).parents);
    }
}
