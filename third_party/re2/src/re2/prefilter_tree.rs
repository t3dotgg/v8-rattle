// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter_tree.cc, third_party/re2/src/re2/prefilter_tree.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope::New;
use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::str_format;
use crate::lib::algorithm::{find_ptr___wrap_iter_6, sort_ptr___wrap_iter};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorI32Allocator, VectorPrefilter, VectorPrefilterTreeEntry, VectorStringAllocator, VectorUsizePairAllocatorI32,
};
use crate::test_::unittests::copies::lib::algorithm::stable_sort;
use crate::test_::unittests::copies::lib::math::log;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPrefilter};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorPrefilter, RawHashSetPrefilter,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::re2::src::re2::prefilter::{Prefilter, PrefilterOp, eq};
use crate::third_party::re2::src::re2::sparse_array::{IndexValue, SparseArray};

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
    pub entries: VectorPrefilterTreeEntry,
    /// indices of regexps that always pass through the filter (since we
    /// found no required literals in these regexps).
    pub unfiltered: VectorI32Allocator,
    /// vector of Prefilter for all regexps.
    pub prefilter_vec: VectorPrefilter,
    /// Atom index in returned strings to entry id mapping.
    pub atom_index_to_id: VectorI32Allocator,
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
    pub unsafe fn call(self, a: *const Prefilter) -> usize {
        HashImpl::<Prefilter> { _empty: 0, _of: std::marker::PhantomData }.call::<*const Prefilter>(a)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterEqual {
    pub _empty: u8,
}

impl PrefilterEqual {
    #[inline]
    pub unsafe fn call(self, a: *const Prefilter, b: *const Prefilter) -> bool { eq(a, b) }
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
    pub parents: VectorI32Allocator,
    /// When this node is ready to trigger the parent, what are the
    /// regexps that are triggered.
    pub regexps: VectorI32Allocator,
}

impl PrefilterTreeEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { propagate_up_at_count: 0, parents: VectorI32Allocator::new(), regexps: VectorI32Allocator::new() }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            propagate_up_at_count: (*p1).propagate_up_at_count,
            parents: VectorI32Allocator::new_move(&raw mut (*p1).parents),
            regexps: VectorI32Allocator::new_move(&raw mut (*p1).regexps),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).regexps);
        VectorI32Allocator::destroy(&raw mut (*this).parents);
    }
}

impl New for PrefilterTreeEntry {
    #[inline(always)]
    unsafe fn new() -> Self { PrefilterTreeEntry::new() }
}

impl modules_fuzztest::New<*mut PrefilterTreeEntry, false, (), (), (), false> for PrefilterTreeEntry {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { PrefilterTreeEntry::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PrefilterTreeEntry::destroy(this) }
}

pub const EXTRA_DEBUG: bool = false;

impl PrefilterTree {
    pub unsafe fn construct(this: *mut Self) {
        (*this).entries = VectorPrefilterTreeEntry::new();
        (*this).unfiltered = VectorI32Allocator::new();
        (*this).prefilter_vec = VectorPrefilter::new();
        (*this).atom_index_to_id = VectorI32Allocator::new();
        (*this).compiled = false;
        (*this).min_atom_len = 3;
    }

    pub unsafe fn construct_with_min_atom_len(this: *mut Self, min_atom_len: i32) {
        (*this).entries = VectorPrefilterTreeEntry::new();
        (*this).unfiltered = VectorI32Allocator::new();
        (*this).prefilter_vec = VectorPrefilter::new();
        (*this).atom_index_to_id = VectorI32Allocator::new();
        (*this).compiled = false;
        (*this).min_atom_len = min_atom_len;
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut i: usize = 0;
        while i < VectorPrefilter::size(&raw const (*this).prefilter_vec) {
            let p = *VectorPrefilter::index(&raw mut (*this).prefilter_vec, i);
            if !p.is_null() {
                Prefilter::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            i += 1;
        }
        VectorI32Allocator::destroy(&raw mut (*this).atom_index_to_id);
        VectorPrefilter::destroy(&raw mut (*this).prefilter_vec);
        VectorI32Allocator::destroy(&raw mut (*this).unfiltered);
        VectorPrefilterTreeEntry::destroy_2(&raw mut (*this).entries);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for PrefilterTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PrefilterTree::destroy(this) }
}

impl PrefilterTree {
    /// Adds the prefilter for the next regexp. Note that we assume that
    /// Add called sequentially for all regexps. All Add calls
    /// must precede Compile.
    pub unsafe fn add(this: *mut Self, mut prefilter: *mut Prefilter) {
        if (*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    41,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<26>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Add called after Compile.\0"),
                ));
            }
            return;
        }
        if !prefilter.is_null() && !Self::keep_node(this, prefilter) {
            if !prefilter.is_null() {
                Prefilter::destroy(prefilter);
                rt::operator_delete(prefilter as *mut rt::c_void);
            }
            prefilter = std::ptr::null_mut::<Prefilter>();
        }
        VectorPrefilter::push_back(&raw mut (*this).prefilter_vec, prefilter);
    }

    /// The Compile returns a vector of string in atom_vec.
    /// Call this after all the prefilters are added through Add.
    /// No calls to Add after Compile are allowed.
    /// The caller should use the returned set of strings to do string matching.
    /// Each time a string matches, the corresponding index then has to be
    /// and passed to regexps_given_strings below.
    pub unsafe fn compile(this: *mut Self, atom_vec: *mut VectorStringAllocator) {
        if (*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    54,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Compile called already.\0"),
                ));
            }
            return;
        }
        // Some legacy users of PrefilterTree call Compile() before
        // adding any regexps and expect Compile() to have no effect.
        if VectorPrefilter::empty(&raw const (*this).prefilter_vec) {
            return;
        }
        (*this).compiled = true;
        rt::scoped!(FlatHashSetPrefilter, nodes = FlatHashSetPrefilter::new());
        Self::assign_unique_ids(this, &raw mut nodes, atom_vec);
        if EXTRA_DEBUG {
            Self::print_debug_info(this, &raw mut nodes);
        }
    }

    /// Returns the prefilter node that has the same atom/subs as this
    /// node. For the canonical node, returns node. Assumes that the
    /// children of node have already been assigned unique ids.
    pub unsafe fn canonical_node(
        this: *mut Self,
        nodes: *mut FlatHashSetPrefilter,
        node: *mut Prefilter,
    ) -> *mut Prefilter {
        let iter = RawHashSetConstIteratorPrefilter::new(RawHashSetPrefilter::find::<
            *mut Prefilter,
            *mut Prefilter,
            *mut Prefilter,
            FlatHashSetPolicy<*mut Prefilter>,
        >(nodes as *mut RawHashSetPrefilter, &raw const node));
        if ne(
            &raw const iter,
            &RawHashSetConstIteratorPrefilter::new(RawHashSetPrefilter::end::<*mut Prefilter>(
                nodes as *mut RawHashSetPrefilter,
            )),
        ) {
            return *RawHashSetConstIteratorPrefilter::deref(&raw const iter);
        }
        std::ptr::null_mut::<Prefilter>()
    }

    /// Returns true if the prefilter node should be kept.
    pub unsafe fn keep_node(this: *const Self, node: *mut Prefilter) -> bool {
        if node.is_null() {
            return false;
        }
        match Prefilter::op(node) {
            PrefilterOp::ALL | PrefilterOp::NONE => false,
            PrefilterOp::ATOM => <basic_string<i8>>::size(Prefilter::atom(node)) >= (*this).min_atom_len as usize,
            PrefilterOp::AND => {
                let mut j: i32 = 0;
                let subs = Prefilter::subs(node);
                let mut i: usize = 0;
                while i < VectorPrefilter::size(subs) {
                    if Self::keep_node(this, *VectorPrefilter::index(subs, i)) {
                        let v = j;
                        j = v.wrapping_add(1);
                        *VectorPrefilter::index(subs, v as usize) = *VectorPrefilter::index(subs, i);
                    } else {
                        let p = *VectorPrefilter::index(subs, i);
                        if !p.is_null() {
                            Prefilter::destroy(p);
                            rt::operator_delete(p as *mut rt::c_void);
                        }
                    }
                    i += 1;
                }
                VectorPrefilter::resize(subs, j as usize);
                j > 0
            }
            PrefilterOp::OR => {
                let mut i: usize = 0;
                while i < VectorPrefilter::size(Prefilter::subs(node)) {
                    if !Self::keep_node(this, *VectorPrefilter::index(Prefilter::subs(node), i)) {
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
        this: *mut Self,
        nodes: *mut FlatHashSetPrefilter,
        atom_vec: *mut VectorStringAllocator,
    ) {
        VectorStringAllocator::clear_2(atom_vec);
        // Build vector of all filter nodes, sorted topologically
        // from top to bottom in v.
        rt::scoped!(VectorPrefilter, v = VectorPrefilter::new());
        // Add the top level nodes of each regexp prefilter.
        let mut i: usize = 0;
        while i < VectorPrefilter::size(&raw const (*this).prefilter_vec) {
            let f = *VectorPrefilter::index(&raw mut (*this).prefilter_vec, i);
            if f.is_null() {
                VectorI32Allocator::push_back_move_move(&raw mut (*this).unfiltered, i as i32);
            }
            // We push NULL also on to v, so that we maintain the
            // mapping of index==regexpid for level=0 prefilter nodes.
            VectorPrefilter::push_back(&raw mut v, f);
            i += 1;
        }
        // Now add all the descendant nodes.
        let mut i: usize = 0;
        while i < VectorPrefilter::size(&raw const v) {
            'next: {
                let f = *VectorPrefilter::index(&raw mut v, i);
                if f.is_null() {
                    break 'next;
                }
                if matches!(Prefilter::op(f), PrefilterOp::AND) || matches!(Prefilter::op(f), PrefilterOp::OR) {
                    let subs = Prefilter::subs(f) as *const VectorPrefilter;
                    let mut j: usize = 0;
                    while j < VectorPrefilter::size(subs) {
                        VectorPrefilter::push_back(&raw mut v, *VectorPrefilter::index_const(subs, j));
                        j += 1;
                    }
                }
            }
            i += 1;
        }
        // Identify unique nodes.
        let mut unique_id: i32 = 0;
        let mut i = (VectorPrefilter::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let mut node = *VectorPrefilter::index(&raw mut v, i as usize);
                if node.is_null() {
                    break 'next;
                }
                Prefilter::set_unique_id(node, -1);
                let canonical = Self::canonical_node(this, nodes, node);
                if canonical.is_null() {
                    // Any further nodes that have the same atom/subs
                    // will find this node as the canonical node.
                    RawHashSetPrefilter::emplace::<*mut *mut Prefilter>(
                        nodes as *mut RawHashSetPrefilter,
                        &raw mut node,
                    );
                    if matches!(Prefilter::op(node), PrefilterOp::ATOM) {
                        VectorStringAllocator::push_back_string_basic_string_2(atom_vec, Prefilter::atom(node));
                        VectorI32Allocator::push_back(&raw mut (*this).atom_index_to_id, unique_id);
                    }
                    Prefilter::set_unique_id(node, {
                        let v_2 = unique_id;
                        unique_id = v_2.wrapping_add(1);
                        v_2
                    });
                } else {
                    Prefilter::set_unique_id(node, Prefilter::unique_id(canonical));
                }
            }
            i -= 1;
        }
        VectorPrefilterTreeEntry::resize_usize_2(&raw mut (*this).entries, unique_id as usize);
        // Fill the entries.
        let mut i = (VectorPrefilter::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *VectorPrefilter::index(&raw mut v, i as usize);
                if prefilter.is_null() {
                    break 'next;
                }
                if Self::canonical_node(this, nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = Prefilter::unique_id(prefilter);
                match Prefilter::op(prefilter) {
                    PrefilterOp::ATOM => {
                        (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, id as usize))
                            .propagate_up_at_count = 1;
                    }
                    PrefilterOp::OR | PrefilterOp::AND => {
                        // For each child, we append our id to the child's list of
                        // parent ids... unless we happen to have done so already.
                        // The number of appends is the number of unique children,
                        // which allows correct upward propagation from AND nodes.
                        let mut up_count: i32 = 0;
                        let mut j: usize = 0;
                        while j < VectorPrefilter::size(Prefilter::subs(prefilter)) {
                            let child_id = Prefilter::unique_id(*VectorPrefilter::index(Prefilter::subs(prefilter), j));
                            let parents = &raw mut (*VectorPrefilterTreeEntry::index(
                                &raw mut (*this).entries,
                                child_id as usize,
                            ))
                            .parents;
                            if VectorI32Allocator::empty(parents) || *VectorI32Allocator::back(parents) != id {
                                VectorI32Allocator::push_back(parents, id);
                                up_count = up_count.wrapping_add(1);
                            }
                            j += 1;
                        }
                        (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, id as usize))
                            .propagate_up_at_count =
                            if matches!(Prefilter::op(prefilter), PrefilterOp::AND) { up_count } else { 1 };
                    }
                    _ => {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p(),
                                c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                                181,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_v_prefilter_op(
                                LogMessage::shl_i8::<16>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Unexpected op: \0"),
                                ),
                                &Prefilter::op(prefilter),
                            ));
                        }
                        return;
                    }
                }
            }
            i -= 1;
        }
        // For top level nodes, populate regexp id.
        let mut i: usize = 0;
        while i < VectorPrefilter::size(&raw const (*this).prefilter_vec) {
            'next: {
                if (*VectorPrefilter::index(&raw mut (*this).prefilter_vec, i)).is_null() {
                    break 'next;
                }
                let id = Prefilter::unique_id(Self::canonical_node(
                    this,
                    nodes,
                    *VectorPrefilter::index(&raw mut (*this).prefilter_vec, i),
                ));
                let entry = VectorPrefilterTreeEntry::index(&raw mut (*this).entries, id as usize);
                VectorI32Allocator::push_back_move_move(&raw mut (*entry).regexps, i as i32);
            }
            i += 1;
        }
        // Lastly, using probability-based heuristics, we identify nodes
        // that trigger too many parents and then we try to prune edges.
        // We use logarithms below to avoid the likelihood of underflow.
        let log_num_regexps = log(VectorPrefilter::size(&raw const (*this).prefilter_vec)
            .wrapping_sub(VectorI32Allocator::size(&raw const (*this).unfiltered)));
        // Hoisted this above the loop so that we don't thrash the heap.
        rt::scoped!(VectorUsizePairAllocatorI32, entries_by_num_edges = VectorUsizePairAllocatorI32::new());
        let mut i = (VectorPrefilter::size(&raw const v) as i32).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let prefilter = *VectorPrefilter::index(&raw mut v, i as usize);
                // Pruning applies only to AND nodes because it "just" reduces
                // precision; applied to OR nodes, it would break correctness.
                if prefilter.is_null() || !matches!(Prefilter::op(prefilter), PrefilterOp::AND) {
                    break 'next;
                }
                if Self::canonical_node(this, nodes, prefilter) != prefilter {
                    break 'next;
                }
                let id = Prefilter::unique_id(prefilter);
                // Sort the current node's children by the numbers of parents.
                VectorUsizePairAllocatorI32::clear(&raw mut entries_by_num_edges);
                let mut j: usize = 0;
                while j < VectorPrefilter::size(Prefilter::subs(prefilter)) {
                    let child_id = Prefilter::unique_id(*VectorPrefilter::index(Prefilter::subs(prefilter), j));
                    let parents =
                        &raw const (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, child_id as usize))
                            .parents;
                    VectorUsizePairAllocatorI32::emplace_back::<usize, i32, usize, *mut i32>(
                        &raw mut entries_by_num_edges,
                        VectorI32Allocator::size(parents),
                        child_id,
                    );
                    j += 1;
                }
                stable_sort(
                    VectorUsizePairAllocatorI32::begin(&raw mut entries_by_num_edges),
                    VectorUsizePairAllocatorI32::end(&raw mut entries_by_num_edges),
                );
                // A running estimate of how many regexps will be triggered by
                // pruning the remaining children's edges to the current node.
                // Our nominal target is one, so the threshold is log(1) == 0;
                // pruning occurs iff the child has more than nine edges left.
                let mut log_num_triggered = log_num_regexps;
                for pair in rt::each(
                    VectorUsizePairAllocatorI32::begin(&raw mut entries_by_num_edges).__i,
                    VectorUsizePairAllocatorI32::end(&raw mut entries_by_num_edges).__i,
                ) {
                    let child_id = (*pair).second;
                    let parents =
                        &raw mut (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, child_id as usize))
                            .parents;
                    if log_num_triggered > 0.0 {
                        log_num_triggered += log(VectorI32Allocator::size(parents));
                        log_num_triggered -= log_num_regexps;
                    } else if VectorI32Allocator::size(parents) > 9 {
                        let it = find_ptr___wrap_iter_6::<i32>(
                            VectorI32Allocator::begin(parents),
                            VectorI32Allocator::end(parents),
                            id,
                        );
                        if !eq_wrap_iter::<i32>(it, VectorI32Allocator::end(parents)) {
                            VectorI32Allocator::erase_ptr___wrap_iter(parents, __wrap_iter::<*const i32>::from_ptr(it));
                            let p = &raw mut (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, id as usize))
                                .propagate_up_at_count;
                            *p = (*p).wrapping_sub(1);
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
        this: *const Self,
        matched_atoms: *const VectorI32Allocator,
        regexps: *mut VectorI32Allocator,
    ) {
        VectorI32Allocator::clear(regexps);
        if !(*this).compiled {
            // Some legacy users of PrefilterTree call Compile() before
            // adding any regexps and expect Compile() to have no effect.
            // This kludge is a counterpart to that kludge.
            if VectorPrefilter::empty(&raw const (*this).prefilter_vec) {
                return;
            }
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    280,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<43>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"RegexpsGivenStrings called before Compile.\0"),
                ));
            }
            let mut i: usize = 0;
            while i < VectorPrefilter::size(&raw const (*this).prefilter_vec) {
                VectorI32Allocator::push_back_move_move(regexps, i as i32);
                i += 1;
            }
        } else {
            rt::scoped!(
                SparseArray<i32>,
                regexps_map =
                    SparseArray::<i32>::with_max_size(VectorPrefilter::size(&raw const (*this).prefilter_vec) as i32)
            );
            rt::scoped!(VectorI32Allocator, matched_atom_ids = VectorI32Allocator::new());
            let mut j: usize = 0;
            while j < VectorI32Allocator::size(matched_atoms) {
                VectorI32Allocator::push_back(
                    &raw mut matched_atom_ids,
                    *VectorI32Allocator::index_const(
                        &raw const (*this).atom_index_to_id,
                        *VectorI32Allocator::index_const(matched_atoms, j) as usize,
                    ),
                );
                j += 1;
            }
            Self::propagate_match(this, &raw const matched_atom_ids, &raw mut regexps_map);
            let mut it = SparseArray::<i32>::begin(&raw mut regexps_map) as *const IndexValue<i32>;
            while it != SparseArray::<i32>::end(&raw mut regexps_map) as *const IndexValue<i32> {
                VectorI32Allocator::push_back_move_move(regexps, (*it).index());
                it = it.add(1);
            }
            VectorI32Allocator::insert_with_last_ptr___wrap_iter_ptr___wrap_iter(
                regexps,
                __wrap_iter::<*const i32>::from_ptr(VectorI32Allocator::end(regexps)),
                VectorI32Allocator::begin_const(&raw const (*this).unfiltered),
                VectorI32Allocator::end_const(&raw const (*this).unfiltered),
            );
        }
        sort_ptr___wrap_iter::<i32>(VectorI32Allocator::begin(regexps), VectorI32Allocator::end(regexps));
    }

    /// Given the matching atoms, find the regexps to be triggered.
    pub unsafe fn propagate_match(
        this: *const Self,
        atom_ids: *const VectorI32Allocator,
        regexps: *mut SparseArray<i32>,
    ) {
        rt::scoped!(
            SparseArray<i32>,
            count =
                SparseArray::<i32>::with_max_size(VectorPrefilterTreeEntry::size(&raw const (*this).entries) as i32)
        );
        rt::scoped!(
            SparseArray<i32>,
            work = SparseArray::<i32>::with_max_size(VectorPrefilterTreeEntry::size(&raw const (*this).entries) as i32)
        );
        let mut i: usize = 0;
        while i < VectorI32Allocator::size(atom_ids) {
            SparseArray::<i32>::set(&raw mut work, *VectorI32Allocator::index_const(atom_ids, i), &1);
            i += 1;
        }
        let mut it = SparseArray::<i32>::begin(&raw mut work) as *const IndexValue<i32>;
        while it != SparseArray::<i32>::end(&raw mut work) as *const IndexValue<i32> {
            let entry = VectorPrefilterTreeEntry::index_const(&raw const (*this).entries, (*it).index() as usize);
            // Record regexps triggered.
            let mut i: usize = 0;
            while i < VectorI32Allocator::size(&raw const (*entry).regexps) {
                SparseArray::<i32>::set(regexps, *VectorI32Allocator::index_const(&raw const (*entry).regexps, i), &1);
                i += 1;
            }
            let mut c: i32 = 0;
            // Pass trigger up to parents.
            for j in rt::values(
                VectorI32Allocator::begin_const(&raw const (*entry).parents).__i,
                VectorI32Allocator::end_const(&raw const (*entry).parents).__i,
            ) {
                let parent = VectorPrefilterTreeEntry::index_const(&raw const (*this).entries, j as usize);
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
    pub unsafe fn print_prefilter(this: *mut Self, regexpid: i32) {
        {
            rt::temp!(t, LogMessage);
            rt::temp!(t_2, basic_string<i8>);
            construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 334);
            rt::zeroed!(Voidify).and(shl(LogMessage::internal_stream(t.live()), {
                Self::debug_node_string(
                    t_2.p(),
                    this,
                    *VectorPrefilter::index(&raw mut (*this).prefilter_vec, regexpid as usize),
                );
                t_2.live()
            }));
        }
    }

    /// Used for debugging.
    pub unsafe fn print_debug_info(this: *mut Self, nodes: *mut FlatHashSetPrefilter) {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 338);
            rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                LogMessage::shl_i8::<16>(LogMessage::internal_stream(t.live()), rt::literal(b"#Unique Atoms: \0")),
                VectorI32Allocator::size(&raw const (*this).atom_index_to_id),
            ));
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 339);
            rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                LogMessage::shl_i8::<16>(LogMessage::internal_stream(t.live()), rt::literal(b"#Unique Nodes: \0")),
                VectorPrefilterTreeEntry::size(&raw const (*this).entries),
            ));
        }
        let mut i: usize = 0;
        while i < VectorPrefilterTreeEntry::size(&raw const (*this).entries) {
            let parents = &raw const (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, i)).parents;
            let regexps = &raw const (*VectorPrefilterTreeEntry::index(&raw mut (*this).entries, i)).regexps;
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    344,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                    LogMessage::shl_i8::<5>(
                        LogMessage::shl_usize(
                            LogMessage::shl_i8::<5>(
                                LogMessage::shl_usize(
                                    LogMessage::shl_i8::<10>(
                                        LogMessage::internal_stream(t.live()),
                                        rt::literal(b"EntryId: \0"),
                                    ),
                                    i,
                                ),
                                rt::literal(b" N: \0"),
                            ),
                            VectorI32Allocator::size(parents),
                        ),
                        rt::literal(b" R: \0"),
                    ),
                    VectorI32Allocator::size(regexps),
                ));
            }
            for parent in
                rt::values(VectorI32Allocator::begin_const(parents).__i, VectorI32Allocator::end_const(parents).__i)
            {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p(),
                        c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                        347,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(LogMessage::internal_stream(t.live()), parent));
                }
            }
            i += 1;
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(), 349);
            rt::zeroed!(Voidify)
                .and(LogMessage::shl_i8::<5>(LogMessage::internal_stream(t.live()), rt::literal(b"Set:\0")));
        }
        let mut iter =
            RawHashSetConstIteratorPrefilter::new(RawHashSetPrefilter::begin(nodes as *mut RawHashSetPrefilter));
        while ne(
            &raw const iter,
            &RawHashSetConstIteratorPrefilter::new(RawHashSetPrefilter::end::<*mut Prefilter>(
                nodes as *mut RawHashSetPrefilter,
            )),
        ) {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p(),
                    c"../../third_party/re2/src/re2/prefilter_tree.cc".as_ptr(),
                    352,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                    LogMessage::shl_i8::<9>(LogMessage::internal_stream(t.live()), rt::literal(b"NodeId: \0")),
                    Prefilter::unique_id(*RawHashSetConstIteratorPrefilter::deref(&raw const iter)),
                ));
            }
            RawHashSetConstIteratorPrefilter::inc(&raw mut iter);
        }
    }

    /// Recursively constructs a readable prefilter string.
    pub unsafe fn debug_node_string(ret: *mut basic_string<i8>, this: *const Self, node: *mut Prefilter) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _node_string = rt::guard(ret);
        if matches!(Prefilter::op(node), PrefilterOp::ATOM) {
            <basic_string<i8>>::add_assign(ret, Prefilter::atom(node));
        } else {
            // Adding the operation disambiguates AND and OR nodes.
            <basic_string<i8>>::add_assign_2(
                ret,
                if matches!(Prefilter::op(node), PrefilterOp::AND) { c"AND".as_ptr() } else { c"OR".as_ptr() },
            );
            <basic_string<i8>>::add_assign_2(ret, c"(".as_ptr());
            let mut i: usize = 0;
            while i < VectorPrefilter::size(Prefilter::subs(node)) {
                if i > 0 {
                    <basic_string<i8>>::add_assign_i8(ret, b',' as i8);
                }
                {
                    let mut t = rt::room!(FormatSpecTemplate<655355>);
                    let mut t_2 = rt::room!(i32);
                    rt::temp!(t_3, basic_string<i8>);
                    str_format::<655355, *const i32, i32>(
                        t_3.p(),
                        {
                            t = FormatSpecTemplate::<655355>::new(c"%d".as_ptr());
                            &raw const t
                        },
                        {
                            t_2 = Prefilter::unique_id(*VectorPrefilter::index(Prefilter::subs(node), i));
                            &raw const t_2
                        },
                    );
                    <basic_string<i8>>::add_assign(ret, t_3.live());
                }
                <basic_string<i8>>::add_assign_2(ret, c":".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::debug_node_string(t.p(), this, *VectorPrefilter::index(Prefilter::subs(node), i));
                    <basic_string<i8>>::add_assign(ret, t.live());
                }
                i += 1;
            }
            <basic_string<i8>>::add_assign_2(ret, c")".as_ptr());
        }
        core::mem::forget(_node_string);
    }
}
