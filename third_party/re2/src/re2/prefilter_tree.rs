// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter_tree.cc, third_party/re2/src/re2/prefilter_tree.h

use std::marker::PhantomData;
use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::str_format_with_arg;
use crate::lib::algorithm::{find_ptr_wrap_iter_4, sort_wrap_iter};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::{VectorUsizePairI32, vector};
use crate::test_::unittests::copies::lib::algorithm::stable_sort;
use crate::test_::unittests::copies::lib::math::log;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPrefilter};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorPrefilter, raw_hash_set_2_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::re2::src::re2::prefilter::{Prefilter, PrefilterOp, eq};
use crate::third_party::re2::src::re2::sparse_array::SparseArray;
use rt::{Place as _, Ptr, Text as _};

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
    pub entries: vector<PrefilterTreeEntry, allocator<PrefilterTreeEntry>>,
    /// indices of regexps that always pass through the filter (since we
    /// found no required literals in these regexps).
    pub unfiltered: vector<i32, allocator<i32>>,
    /// vector of Prefilter for all regexps.
    pub prefilter_vec: vector<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>,
    /// Atom index in returned strings to entry id mapping.
    pub atom_index_to_id: vector<i32, allocator<i32>>,
    /// Has the prefilter tree been compiled.
    pub compiled: bool,
    /// Strings less than this length are not stored as atoms.
    pub min_atom_len: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterHash {
    pub _empty: u8,
}

impl PrefilterHash {
    #[inline]
    pub unsafe fn call(self, a: Ptr<Prefilter>) -> usize {
        HashImpl::<Prefilter> { _empty: 0, _of: PhantomData }.call(a)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterEqual {
    pub _empty: u8,
}

impl PrefilterEqual {
    #[inline]
    pub unsafe fn call(self, a: Ptr<Prefilter>, b: Ptr<Prefilter>) -> bool { eq(a, b) }
}

/// Each unique node has a corresponding Entry that helps in
/// passing the matching trigger information along the tree.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterTreeEntry {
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
    pub parents: vector<i32, allocator<i32>>,
    /// When this node is ready to trigger the parent, what are the
    /// regexps that are triggered.
    pub regexps: vector<i32, allocator<i32>>,
}

impl PrefilterTreeEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { propagate_up_at_count: 0, parents: vector::new(), regexps: vector::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            propagate_up_at_count: other.propagate_up_at_count,
            parents: vector::new_move(other.parents.p()),
            regexps: vector::new_move(other.regexps.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.regexps.destroy();
        self.parents.destroy();
    }
}

rt::forward!(PrefilterTreeEntry as New: new() -> Self = Self::new);
rt::forward!(PrefilterTreeEntry as NewWithZone<Ptr<PrefilterTreeEntry>, false, (), (), (), false>: new(other: Ptr<PrefilterTreeEntry>) -> Self = Self::new_move);

pub const EXTRA_DEBUG: bool = false;

impl PrefilterTree {
    pub unsafe fn construct(&self) {
        self.m().entries = vector::<PrefilterTreeEntry, allocator<PrefilterTreeEntry>>::new();
        self.m().unfiltered = vector::<i32, allocator<i32>>::new();
        self.m().prefilter_vec = vector::<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>::new();
        self.m().atom_index_to_id = vector::<i32, allocator<i32>>::new();
        self.m().compiled = false;
        self.m().min_atom_len = 3;
    }

    pub unsafe fn construct_with_min_atom_len(&self, min_atom_len: i32) {
        self.m().entries = vector::<PrefilterTreeEntry, allocator<PrefilterTreeEntry>>::new();
        self.m().unfiltered = vector::<i32, allocator<i32>>::new();
        self.m().prefilter_vec = vector::<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>::new();
        self.m().atom_index_to_id = vector::<i32, allocator<i32>>::new();
        self.m().compiled = false;
        self.m().min_atom_len = min_atom_len;
    }

    pub unsafe fn destroy(&self) {
        let mut i: usize = 0;
        while i < self.prefilter_vec.size() {
            let p = *self.prefilter_vec.index_mut(i);
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            i += 1;
        }
        self.atom_index_to_id.destroy();
        self.prefilter_vec.destroy();
        self.unfiltered.destroy();
        self.entries.destroy_2();
    }

    /// Adds the prefilter for the next regexp. Note that we assume that
    /// Add called sequentially for all regexps. All Add calls
    /// must precede Compile.
    pub unsafe fn add(&self, mut prefilter: Ptr<Prefilter>) {
        if self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    41,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live().internal_stream().shl_i8::<26>(Ptr::new(rt::literal(b"Add called after Compile.\0"))),
                );
            }
            return;
        }
        if !prefilter.is_null() && !self.keep_node(prefilter) {
            if !prefilter.is_null() {
                prefilter.destroy();
                rt::operator_delete(prefilter.cast::<rt::c_void>());
            }
            prefilter = Ptr::null();
        }
        self.prefilter_vec.push_back_copy(prefilter);
    }

    /// The Compile returns a vector of string in atom_vec.
    /// Call this after all the prefilters are added through Add.
    /// No calls to Add after Compile are allowed.
    /// The caller should use the returned set of strings to do string matching.
    /// Each time a string matches, the corresponding index then has to be
    /// and passed to regexps_given_strings below.
    pub unsafe fn compile(&self, atom_vec: Ptr<vector<string, allocator<string>>>) {
        if self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    54,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<24>(Ptr::new(rt::literal(b"Compile called already.\0"))));
            }
            return;
        }
        // Some legacy users of PrefilterTree call Compile() before
        // adding any regexps and expect Compile() to have no effect.
        if self.prefilter_vec.empty() {
            return;
        }
        self.m().compiled = true;
        rt::scoped!(FlatHashSetPrefilter, nodes = FlatHashSetPrefilter::new());
        self.assign_unique_ids(nodes.p(), atom_vec);
        if EXTRA_DEBUG {
            self.print_debug_info(nodes.p());
        }
    }

    /// Returns the prefilter node that has the same atom/subs as this
    /// node. For the canonical node, returns node. Assumes that the
    /// children of node have already been assigned unique ids.
    pub unsafe fn canonical_node(&self, nodes: Ptr<FlatHashSetPrefilter>, node: Ptr<Prefilter>) -> Ptr<Prefilter> {
        let iter = RawHashSetConstIteratorPrefilter::new(raw_hash_set_2_2::<
            FlatHashSetPolicy<Ptr<Prefilter>>,
            PrefilterHash,
            PrefilterEqual,
        >::find::<Ptr<Prefilter>, Ptr<Prefilter>, Ptr<Prefilter>>(
            &*nodes, node.p()
        ));
        if ne(
            iter.p(),
            Ptr::to(&mut RawHashSetConstIteratorPrefilter::new(raw_hash_set_2_2::<
                FlatHashSetPolicy<Ptr<Prefilter>>,
                PrefilterHash,
                PrefilterEqual,
            >::end_mut::<Ptr<Prefilter>>(&*nodes))),
        ) {
            return *iter.deref();
        }
        Ptr::null()
    }

    /// Returns true if the prefilter node should be kept.
    pub unsafe fn keep_node(&self, node: Ptr<Prefilter>) -> bool {
        if node.is_null() {
            return false;
        }
        match node.op() {
            PrefilterOp::ALL | PrefilterOp::NONE => false,
            PrefilterOp::ATOM => node.atom().size() >= self.min_atom_len as usize,
            PrefilterOp::AND => {
                let mut j: i32 = 0;
                let subs = node.subs();
                let mut i: usize = 0;
                while i < subs.size() {
                    if self.keep_node(*subs.index_mut(i)) {
                        *subs
                            .index_mut({
                                let v = j;
                                j = v.wrapping_add(1);
                                v
                            } as usize)
                            .m() = *subs.index_mut(i);
                    } else {
                        let p = *subs.index_mut(i);
                        if !p.is_null() {
                            p.destroy();
                            rt::operator_delete(p.cast::<rt::c_void>());
                        }
                    }
                    i += 1;
                }
                subs.resize(j as usize);
                j > 0
            }
            PrefilterOp::OR => {
                let mut i: usize = 0;
                while i < node.subs().size() {
                    if !self.keep_node(*node.subs().index_mut(i)) {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    /// This function assigns unique ids to various parts of the
    /// prefilter, by looking at if these nodes are already in the
    /// PrefilterTree.
    pub unsafe fn assign_unique_ids(
        &self,
        nodes: Ptr<FlatHashSetPrefilter>,
        atom_vec: Ptr<vector<string, allocator<string>>>,
    ) {
        atom_vec.clear_2();
        // Build vector of all filter nodes, sorted topologically
        // from top to bottom in v.
        rt::scoped!(
            vector<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>,
            v = vector::<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>::new()
        );
        // Add the top level nodes of each regexp prefilter.
        let mut i: usize = 0;
        while i < self.prefilter_vec.size() {
            let f = *self.prefilter_vec.index_mut(i);
            if f.is_null() {
                self.unfiltered.push_back_move(i as i32);
            }
            // We push NULL also on to v, so that we maintain the
            // mapping of index==regexpid for level=0 prefilter nodes.
            v.push_back_copy(f);
            i += 1;
        }
        // Now add all the descendant nodes.
        let mut i: usize = 0;
        while i < v.size() {
            'next: {
                let f = *v.index_mut(i);
                if f.is_null() {
                    break 'next;
                }
                if matches!(f.op(), PrefilterOp::AND) || matches!(f.op(), PrefilterOp::OR) {
                    let subs = f.subs();
                    let mut j: usize = 0;
                    while j < subs.size() {
                        v.push_back_copy(*subs.index(j));
                        j += 1;
                    }
                }
            }
            i += 1;
        }
        // Identify unique nodes.
        let mut unique_id: i32 = 0;
        let mut i = (v.size() as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let mut node = *v.index_mut(i as usize);
                if node.is_null() {
                    break 'next;
                }
                node.set_unique_id(-1);
                let canonical = self.canonical_node(nodes, node);
                if canonical.is_null() {
                    // Any further nodes that have the same atom/subs
                    // will find this node as the canonical node.
                    raw_hash_set_2_2::<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual>::emplace::<
                        Ptr<Ptr<Prefilter>>,
                        Ptr<Prefilter>,
                    >(&*nodes, node.p());
                    if matches!(node.op(), PrefilterOp::ATOM) {
                        atom_vec.push_back_copy_3(node.atom());
                        self.atom_index_to_id.push_back_copy(unique_id);
                    }
                    node.set_unique_id({
                        let v_2 = unique_id;
                        unique_id = v_2.wrapping_add(1);
                        v_2
                    });
                } else {
                    node.set_unique_id(canonical.unique_id());
                }
            }
            i -= 1;
        }
        self.entries.resize_usize_2(unique_id as usize);
        // Fill the entries.
        let mut i = (v.size() as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *v.index_mut(i as usize);
                if prefilter.is_null() {
                    break 'next;
                }
                if self.canonical_node(nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = prefilter.unique_id();
                match prefilter.op() {
                    PrefilterOp::ATOM => {
                        self.entries.index_mut(id as usize).m().propagate_up_at_count = 1;
                    }
                    PrefilterOp::OR | PrefilterOp::AND => {
                        // For each child, we append our id to the child's list of
                        // parent ids... unless we happen to have done so already.
                        // The number of appends is the number of unique children,
                        // which allows correct upward propagation from AND nodes.
                        let mut up_count: i32 = 0;
                        let mut j: usize = 0;
                        while j < prefilter.subs().size() {
                            let child_id = (*prefilter.subs().index_mut(j)).unique_id();
                            let parents = self.entries.index_mut(child_id as usize).parents.p();
                            if parents.empty() || *parents.back_mut() != id {
                                parents.push_back_copy(id);
                                up_count = up_count.wrapping_add(1);
                            }
                            j += 1;
                        }
                        self.entries.index_mut(id as usize).m().propagate_up_at_count =
                            if matches!(prefilter.op(), PrefilterOp::AND) { up_count } else { 1 };
                    }
                    _ => {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                                181,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<16>(Ptr::new(rt::literal(b"Unexpected op: \0")))
                                    .shl_value_prefilter_op(Ptr::to(&mut prefilter.op())),
                            );
                        }
                        return;
                    }
                }
            }
            i -= 1;
        }
        // For top level nodes, populate regexp id.
        let mut i: usize = 0;
        while i < self.prefilter_vec.size() {
            'next: {
                if (*self.prefilter_vec.index_mut(i)).is_null() {
                    break 'next;
                }
                let id = self.canonical_node(nodes, *self.prefilter_vec.index_mut(i)).unique_id();
                let entry = self.entries.index_mut(id as usize);
                entry.regexps.push_back_move(i as i32);
            }
            i += 1;
        }
        // Lastly, using probability-based heuristics, we identify nodes
        // that trigger too many parents and then we try to prune edges.
        // We use logarithms below to avoid the likelihood of underflow.
        let log_num_regexps = log(self.prefilter_vec.size().wrapping_sub(self.unfiltered.size()));
        // Hoisted this above the loop so that we don't thrash the heap.
        rt::scoped!(VectorUsizePairI32, entries_by_num_edges = VectorUsizePairI32::new());
        let mut i = (v.size() as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *v.index_mut(i as usize);
                // Pruning applies only to AND nodes because it "just" reduces
                // precision; applied to OR nodes, it would break correctness.
                if prefilter.is_null() || !matches!(prefilter.op(), PrefilterOp::AND) {
                    break 'next;
                }
                if self.canonical_node(nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = prefilter.unique_id();
                // Sort the current node's children by the numbers of parents.
                entries_by_num_edges.clear();
                let mut j: usize = 0;
                while j < prefilter.subs().size() {
                    let child_id = (*prefilter.subs().index_mut(j)).unique_id();
                    let parents = self.entries.index_mut(child_id as usize).parents.p();
                    entries_by_num_edges.emplace_back_with_2_args::<usize, Ptr<i32>, _, _>(parents.size(), child_id);
                    j += 1;
                }
                stable_sort(entries_by_num_edges.begin_mut(), entries_by_num_edges.end_mut());
                // A running estimate of how many regexps will be triggered by
                // pruning the remaining children's edges to the current node.
                // Our nominal target is one, so the threshold is log(1) == 0;
                // pruning occurs iff the child has more than nine edges left.
                let mut log_num_triggered = log_num_regexps;
                for pair in rt::each(entries_by_num_edges.begin_mut().__i, entries_by_num_edges.end_mut().__i) {
                    let child_id = pair.second;
                    let parents = self.entries.index_mut(child_id as usize).parents.p();
                    if log_num_triggered > 0.0 {
                        log_num_triggered += log(parents.size());
                        log_num_triggered -= log_num_regexps;
                    } else if parents.size() > 9 {
                        let it = find_ptr_wrap_iter_4(parents.begin_mut(), parents.end_mut(), id);
                        if !eq_wrap_iter(it, parents.end_mut()) {
                            parents.erase_ptr(__wrap_iter::from_ptr(it));
                            let p = self.entries.index_mut(id as usize).propagate_up_at_count.p();
                            *p.m() = (*p).wrapping_sub(1);
                        }
                    }
                }
            }
            i -= 1;
        }
    }

    /// Given the indices of the atoms that matched, returns the indexes
    /// of regexps that should be searched.  The matched_atoms should
    /// contain all the ids of string atoms that were found to match the
    /// content. The caller can use any string match engine to perform
    /// this function. This function is thread safe.
    /// Functions for triggering during search.
    pub unsafe fn regexps_given_strings(
        &self,
        matched_atoms: Ptr<vector<i32, allocator<i32>>>,
        regexps: Ptr<vector<i32, allocator<i32>>>,
    ) {
        regexps.clear();
        if !self.compiled {
            // Some legacy users of PrefilterTree call Compile() before
            // adding any regexps and expect Compile() to have no effect.
            // This kludge is a counterpart to that kludge.
            if self.prefilter_vec.empty() {
                return;
            }
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    280,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<43>(Ptr::new(rt::literal(b"RegexpsGivenStrings called before Compile.\0"))),
                );
            }
            let mut i: usize = 0;
            while i < self.prefilter_vec.size() {
                regexps.push_back_move(i as i32);
                i += 1;
            }
        } else {
            rt::scoped!(
                SparseArray<i32>,
                regexps_map = SparseArray::<i32>::with_max_size(self.prefilter_vec.size() as i32)
            );
            rt::scoped!(vector<i32, allocator<i32>>, matched_atom_ids = vector::<i32, allocator<i32>>::new());
            let mut j: usize = 0;
            while j < matched_atoms.size() {
                matched_atom_ids.push_back_copy(*self.atom_index_to_id.index(*matched_atoms.index(j) as usize));
                j += 1;
            }
            self.propagate_match(matched_atom_ids.p(), regexps_map.p());
            let mut it = regexps_map.begin();
            while it != regexps_map.end() {
                regexps.push_back_move(it.index());
                it = it.add(1);
            }
            regexps.insert_copy_with_last(
                __wrap_iter::from_ptr(regexps.end_mut()),
                self.unfiltered.begin(),
                self.unfiltered.end(),
            );
        }
        sort_wrap_iter(regexps.begin_mut(), regexps.end_mut());
    }

    /// Given the matching atoms, find the regexps to be triggered.
    pub unsafe fn propagate_match(&self, atom_ids: Ptr<vector<i32, allocator<i32>>>, regexps: Ptr<SparseArray<i32>>) {
        rt::scoped!(SparseArray<i32>, count = SparseArray::<i32>::with_max_size(self.entries.size() as i32));
        rt::scoped!(SparseArray<i32>, work = SparseArray::<i32>::with_max_size(self.entries.size() as i32));
        let mut i: usize = 0;
        while i < atom_ids.size() {
            work.set(*atom_ids.index(i), Ptr::to(&mut 1));
            i += 1;
        }
        let mut it = work.begin();
        while it != work.end() {
            let entry = self.entries.index(it.index() as usize);
            // Record regexps triggered.
            let mut i: usize = 0;
            while i < entry.regexps.size() {
                regexps.set(*entry.regexps.index(i), Ptr::to(&mut 1));
                i += 1;
            }
            let mut c: i32 = 0;
            // Pass trigger up to parents.
            for j in rt::values(entry.parents.begin().__i, entry.parents.end().__i) {
                let parent = self.entries.index(j as usize);
                // Delay until all the children have succeeded.
                if parent.propagate_up_at_count > 1 {
                    if count.has_index(j) {
                        c = (*count.get_existing(j)).wrapping_add(1);
                        count.set_existing(j, c);
                    } else {
                        c = 1;
                        count.set_new(j, c.p());
                    }
                    if c < parent.propagate_up_at_count {
                        continue;
                    }
                }
                // Trigger the parent.
                work.set(j, Ptr::to(&mut 1));
            }
            it = it.add(1);
        }
    }

    /// Print debug prefilter. Also prints unique ids associated with
    /// nodes of the prefilter of the regexp.
    /// Debugging help.
    pub unsafe fn print_prefilter(&self, regexpid: i32) {
        rt::temp!(t, LogMessage);
        construct_with_file_and_error_tag(
            t.p().raw(),
            c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
            334,
        );
        let a = t.live().internal_stream().raw();
        rt::object!(string, t_2 = self.debug_node_string(*self.prefilter_vec.index_mut(regexpid as usize)));
        rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
    }

    /// Used for debugging.
    pub unsafe fn print_debug_info(&self, nodes: Ptr<FlatHashSetPrefilter>) {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(
                t.p().raw(),
                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                338,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<16>(Ptr::new(rt::literal(b"#Unique Atoms: \0")))
                    .shl_usize(self.atom_index_to_id.size()),
            );
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(
                t.p().raw(),
                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                339,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<16>(Ptr::new(rt::literal(b"#Unique Nodes: \0")))
                    .shl_usize(self.entries.size()),
            );
        }
        let mut i: usize = 0;
        while i < self.entries.size() {
            let parents = self.entries.index_mut(i).parents.p();
            let regexps = self.entries.index_mut(i).regexps.p();
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    344,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<10>(Ptr::new(rt::literal(b"EntryId: \0")))
                        .shl_usize(i)
                        .shl_i8::<5>(Ptr::new(rt::literal(b" N: \0")))
                        .shl_usize(parents.size())
                        .shl_i8::<5>(Ptr::new(rt::literal(b" R: \0")))
                        .shl_usize(regexps.size()),
                );
            }
            for parent in rt::values(parents.begin().__i, parents.end().__i) {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    347,
                );
                rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i32(parent));
            }
            i += 1;
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(
                t.p().raw(),
                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                349,
            );
            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<5>(Ptr::new(rt::literal(b"Set:\0"))));
        }
        let iter = RawHashSetConstIteratorPrefilter::new(raw_hash_set_2_2::<
            FlatHashSetPolicy<Ptr<Prefilter>>,
            PrefilterHash,
            PrefilterEqual,
        >::begin(&*nodes));
        while ne(
            iter.p(),
            Ptr::to(&mut RawHashSetConstIteratorPrefilter::new(raw_hash_set_2_2::<
                FlatHashSetPolicy<Ptr<Prefilter>>,
                PrefilterHash,
                PrefilterEqual,
            >::end_mut::<Ptr<Prefilter>>(&*nodes))),
        ) {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    352,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<9>(Ptr::new(rt::literal(b"NodeId: \0")))
                        .shl_i32((*iter.deref()).unique_id()),
                );
            }
            iter.inc();
        }
    }

    /// Recursively constructs a readable prefilter string.
    pub unsafe fn debug_node_string(&self, ret: Ptr<string>, node: Ptr<Prefilter>) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        let _node_string = rt::guard(ret);
        if matches!(node.op(), PrefilterOp::ATOM) {
            ret.add_assign(node.atom());
        } else {
            // Adding the operation disambiguates AND and OR nodes.
            ret.add_assign_2(if matches!(node.op(), PrefilterOp::AND) { c"AND".p() } else { c"OR".p() });
            ret.add_assign_2(c"(".p());
            let mut i: usize = 0;
            while i < node.subs().size() {
                {
                    if i > 0 {
                        ret.add_assign_i8(b',' as i8);
                    }
                    {
                        let mut t = FormatSpecTemplate::<655355>::new(c"%d".p());
                        let mut t_2 = (*node.subs().index_mut(i)).unique_id();
                        rt::object!(string, t_3 = str_format_with_arg::<i32, 655355>(t.p(), t_2.p()));
                        ret.add_assign(t_3);
                    }
                    ret.add_assign_2(c":".p());
                    rt::object!(string, t = self.debug_node_string(*node.subs().index_mut(i)));
                    ret.add_assign(t);
                }
                i += 1;
            }
            ret.add_assign_2(c")".p());
        }
        core::mem::forget(_node_string);
    }
}
