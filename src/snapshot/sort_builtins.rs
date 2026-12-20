// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/sort-builtins.cc, src/snapshot/sort-builtins.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::istream::{getline, getline_with_dlm, istream};
use crate::imports::{__errno_location, strtol, strtoul};
use crate::include::v8_internal::MB;
use crate::lib::fstream::ifstream;
use crate::lib::hash_table::{HashNodeCallProbabilities, __hash_iterator};
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_node_2, ne_tree_const_iterator};
use crate::lib::unordered_map::{
    BuiltinClusterMap, CallProbabilities, UnorderedMapBuiltin, UnorderedMapCallProbabilities, UnorderedMapI32String,
    UnorderedMapU32Builtin, __hash_map_iterator, eq,
};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_4, check_with_msg, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::copies::lib::algorithm::{remove_if_cluster, sort_with_comp_builtin_density_slot, sort_with_comp_cluster};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProbability {
    /// There are a caller and a callee, we assume caller was invoked
    /// "caller-count" times, it calls callee "call-count" times, the callee was
    /// invoked "callee-count" times. imcoming means the possibity the callee
    /// calls from caller, it was calculted by call-count / callee-count. If
    /// callee-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    /// to too small), we set imcoming as -1.
    pub incoming: i32,
    /// outgoing means the possibity the caller
    /// calls to callee, it was calculted by call-count / caller-count. If
    /// caller-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    /// to too small), we set outgoing as -1. We didn't use outgoing as condition
    /// for reordering builtins yet, but we could try to do some experiments with
    /// it later for obtaining a better order of builtins.
    pub outgoing: i32,
}

impl CallProbability {
    #[inline]
    pub unsafe fn new(incoming: i32, outgoing: i32) -> Self { Self { incoming, outgoing } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter {
    pub min_edge_probability_threshold: i32,
    pub max_cluster_size: u32,
    pub max_density_decrease_threshold: u32,
    pub builtin_call_block_density_marker: string,
    pub builtin_density_marker: string,
    pub clusters: vector<*mut Cluster, allocator<*mut Cluster>>,
    pub builtin_density_order: vector<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>,
    pub call_graph: UnorderedMapCallProbabilities,
    pub builtin_density_map: UnorderedMapU32Builtin,
    pub builtin_size: vector<u32, allocator<u32>>,
    pub builtin_cluster_map: BuiltinClusterMap,
}

/// Pair of denstity of builtin and builtin id.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDensitySlot {
    pub density: u32,
    pub builtin: Builtin,
}

impl BuiltinDensitySlot {
    #[inline]
    pub unsafe fn new(density: u32, builtin: Builtin) -> Self { Self { density, builtin } }
}

impl rt::Destroy for BuiltinsSorter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinsSorter) { BuiltinsSorter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cluster {
    /// Max initialized density was normalized as 10000.
    pub density: u32,
    /// Size of the cluster in bytes.
    pub size: u32,
    pub targets: vector<i32, allocator<i32>>,
    pub sorter: *mut BuiltinsSorter,
}

impl Cluster {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<i32, allocator<i32>>::destroy(&raw mut (*this).targets); }

    pub unsafe fn construct(this: *mut Self, density: u32, size: u32, target: Builtin, sorter: *mut BuiltinsSorter) {
        (*this).density = density;
        (*this).size = size;
        (*this).targets = vector::<i32, allocator<i32>>::new();
        (*this).sorter = sorter;
        check_4!((*this).size, c"size_");
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).targets, target);
        *BuiltinClusterMap::index_copy_builtin(&raw mut (*(*this).sorter).builtin_cluster_map, &raw const target) =
            this;
    }
}

impl BuiltinsSorter {
    pub unsafe fn construct(this: *mut Self) {
        (*this).min_edge_probability_threshold = 10;
        (*this).max_cluster_size = (1 * MB) as u32;
        (*this).max_density_decrease_threshold = 8;
        (*this).builtin_call_block_density_marker = string::with_s(c"block_count".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).builtin_density_marker = string::with_s(c"builtin_count".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).clusters = vector::<*mut Cluster, allocator<*mut Cluster>>::new();
        (*this).builtin_density_order = vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::new();
        (*this).call_graph = UnorderedMapCallProbabilities::new();
        (*this).builtin_density_map = UnorderedMapU32Builtin::new();
        (*this).builtin_size = vector::<u32, allocator<u32>>::new();
        (*this).builtin_cluster_map = BuiltinClusterMap::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        for cls in rt::values(
            vector::<*mut Cluster, allocator<*mut Cluster>>::begin_mut(&raw mut (*this).clusters).__i,
            vector::<*mut Cluster, allocator<*mut Cluster>>::end_mut(&raw mut (*this).clusters).__i,
        ) {
            if !cls.is_null() {
                Cluster::destroy(cls);
                rt::operator_delete(cls as *mut rt::c_void);
            }
        }
        BuiltinClusterMap::destroy(&raw mut (*this).builtin_cluster_map);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).builtin_size);
        UnorderedMapU32Builtin::destroy(&raw mut (*this).builtin_density_map);
        UnorderedMapCallProbabilities::destroy_call_probabilities(&raw mut (*this).call_graph);
        vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::destroy(&raw mut (*this).builtin_density_order);
        vector::<*mut Cluster, allocator<*mut Cluster>>::destroy(&raw mut (*this).clusters);
        string::destroy(&raw mut (*this).builtin_density_marker);
        string::destroy(&raw mut (*this).builtin_call_block_density_marker);
    }
}

impl Cluster {
    pub unsafe fn merge(this: *mut Self, other: *mut Self) {
        for mut builtin in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut (*other).targets).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut (*other).targets).__i,
        ) {
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).targets, builtin);
            BuiltinClusterMap::emplace_builtin::<*mut Self, Self>(
                &raw mut (*(*this).sorter).builtin_cluster_map,
                &raw mut builtin,
                &mut { this },
            );
        }
        (*this).density = rt::div(
            Self::time_approximation(this).wrapping_add(Self::time_approximation(other)),
            (*this).size.wrapping_add((*other).size) as usize,
        ) as u32;
        (*this).size = (*this).size.wrapping_add((*other).size);
        (*other).density = 0;
        (*other).size = 0;
        vector::<i32, allocator<i32>>::clear(&raw mut (*other).targets);
    }

    pub unsafe fn time_approximation(this: *mut Self) -> usize { (*this).size as usize * (*this).density as usize }
}

impl BuiltinsSorter {
    pub unsafe fn initialize_clusters(this: *mut Self) {
        let mut i: u32 = 0;
        while i < vector::<u32, allocator<u32>>::size(&raw const (*this).builtin_size) as u32 {
            'next: {
                let id = Builtins::FromInt(i as i32);
                let kind = Builtins::KindOf(id);
                if kind == Builtins::ASM || kind == Builtins::CPP {
                    // CHECK there is no data for execution count for non TurboFan compiled
                    // builtin.
                    let _cmp = cmp_eq_impl_i32_lhs::<u32>(
                        *UnorderedMapU32Builtin::index_copy_builtin(
                            &raw mut (*this).builtin_density_map,
                            &raw const id,
                        ),
                        0,
                    );
                    rt::check!(_cmp, v8_fatal, c"builtin_density_map_[id] == 0");
                    break 'next;
                }
                let cls = rt::operator_new(size_of::<Cluster>()) as *mut Cluster;
                Cluster::construct(
                    cls,
                    *UnorderedMapU32Builtin::index_copy_builtin(&raw mut (*this).builtin_density_map, &raw const id),
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).builtin_size, i as usize),
                    id,
                    this,
                );
                vector::<*mut Cluster, allocator<*mut Cluster>>::push_back_copy(&raw mut (*this).clusters, cls);
                vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::push_back_move(
                    &raw mut (*this).builtin_density_order,
                    BuiltinDensitySlot::new(
                        *UnorderedMapU32Builtin::index_copy_builtin(
                            &raw mut (*this).builtin_density_map,
                            &raw const id,
                        ),
                        id,
                    ),
                );
            }
            i += 1;
        }
        sort_with_comp_builtin_density_slot(
            vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::begin_mut(
                &raw mut (*this).builtin_density_order,
            ),
            vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::end_mut(
                &raw mut (*this).builtin_density_order,
            ),
            |x: BuiltinDensitySlot, y: BuiltinDensitySlot| x.density > y.density,
        );
    }

    pub unsafe fn find_best_predecessor_of(this: *mut Self, callee: Builtin) -> Builtin {
        let mut best_pred = builtin::NoBuiltinId;
        let mut best_prob: i32 = 0;
        let mut caller_it = UnorderedMapCallProbabilities::begin_mut(&raw mut (*this).call_graph);
        while !eq::<Builtin, CallProbabilities>(
            caller_it,
            UnorderedMapCallProbabilities::end_mut(&raw mut (*this).call_graph),
        ) {
            'next: {
                let caller = (*caller_it.arrow()).first;
                let callees_prob = &raw const (*caller_it.arrow()).second;
                if CallProbabilities::count_builtin_2(callees_prob, &raw const callee) > 0 {
                    let incoming_prob = (*CallProbabilities::at_builtin(callees_prob, &raw const callee)).incoming;
                    if incoming_prob == -1 {
                        // We dont want to merge any cluster with -1 prob, because it means it's
                        // either a non TurboFan compiled builtin or its execution count too
                        // small.
                        break 'next;
                    }
                    if best_pred == builtin::NoBuiltinId || incoming_prob > best_prob {
                        best_pred = caller;
                        best_prob = incoming_prob;
                    }
                }
                if best_prob < (*this).min_edge_probability_threshold || best_pred == builtin::NoBuiltinId {
                    break 'next;
                }
                let pred_cls =
                    *BuiltinClusterMap::index_copy_builtin(&raw mut (*this).builtin_cluster_map, &raw const best_pred);
                let succ_cls =
                    *BuiltinClusterMap::index_copy_builtin(&raw mut (*this).builtin_cluster_map, &raw const callee);
                // Don't merge if the caller and callee are already in same cluster.
                if pred_cls == succ_cls {
                    break 'next;
                }
                // Don't merge clusters if the combined size is too big.
                if (*pred_cls).size.wrapping_add((*succ_cls).size) > (*this).max_cluster_size {
                    break 'next;
                }
                if (*pred_cls).density == 0 {
                    // Some density of cluster after normalized may be 0, in that case we dont
                    // merge them.
                    break 'next;
                }
                check_4!((*pred_cls).size, c"predCls->size_");
                let new_density = rt::div(
                    Cluster::time_approximation(pred_cls).wrapping_add(Cluster::time_approximation(succ_cls)),
                    (*pred_cls).size.wrapping_add((*succ_cls).size) as usize,
                ) as u32;
                // Don't merge clusters if the new merged density is lower too many times
                // than current cluster, to avoid a huge dropping in cluster density, it
                // will harm locality of builtins.
                if rt::div((*pred_cls).density, (*this).max_density_decrease_threshold) > new_density {}
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCallProbabilities>>::post_inc(&raw mut caller_it, 0);
        }
        best_pred
    }

    pub unsafe fn merge_best_predecessors(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::size(
            &raw const (*this).builtin_density_order,
        ) {
            let id = (*vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::index_mut(
                &raw mut (*this).builtin_density_order,
                i,
            ))
            .builtin;
            let succ_cluster =
                *BuiltinClusterMap::index_copy_builtin(&raw mut (*this).builtin_cluster_map, &raw const id);
            let best_pred = Self::find_best_predecessor_of(this, id);
            if best_pred != builtin::NoBuiltinId {
                let pred_cluster =
                    *BuiltinClusterMap::index_copy_builtin(&raw mut (*this).builtin_cluster_map, &raw const best_pred);
                Cluster::merge(pred_cluster, succ_cluster);
            }
            i += 1;
        }
    }

    pub unsafe fn sort_clusters(this: *mut Self) {
        sort_with_comp_cluster(
            vector::<*mut Cluster, allocator<*mut Cluster>>::begin_mut(&raw mut (*this).clusters),
            vector::<*mut Cluster, allocator<*mut Cluster>>::end_mut(&raw mut (*this).clusters),
            |x: *const Cluster, y: *const Cluster| (*x).density > (*y).density,
        );
        vector::<*mut Cluster, allocator<*mut Cluster>>::erase_wrap_iter(
            &raw mut (*this).clusters,
            __wrap_iter::<*const *mut Cluster>::from_ptr(remove_if_cluster(
                vector::<*mut Cluster, allocator<*mut Cluster>>::begin_mut(&raw mut (*this).clusters),
                vector::<*mut Cluster, allocator<*mut Cluster>>::end_mut(&raw mut (*this).clusters),
                |x: *const Cluster| vector::<i32, allocator<i32>>::empty(&raw const (*x).targets),
            )),
            __wrap_iter::<*const *mut Cluster>::from_ptr(vector::<*mut Cluster, allocator<*mut Cluster>>::end_mut(
                &raw mut (*this).clusters,
            )),
        );
    }
}

pub unsafe fn add_builtin_if_not_processed(
    mut builtin: Builtin,
    order: *mut vector<i32, allocator<i32>>,
    processed_builtins: *mut UnorderedSetI32EqualTo,
) -> bool {
    if UnorderedSetI32EqualTo::count_builtin(processed_builtins, &raw const builtin) == 0 {
        vector::<i32, allocator<i32>>::push_back_copy(order, builtin);
        UnorderedSetI32EqualTo::emplace_builtin(processed_builtins, &raw mut builtin);
        return true;
    }
    false
}

impl BuiltinsSorter {
    pub unsafe fn process_block_count_line_info(
        this: *mut Self,
        line_stream: *mut istringstream,
        name2id: *mut UnorderedMapI32String,
    ) {
        // Any line starting with kBuiltinCallBlockDensityMarker is a normalized
        // execution count of block with call. The format is:
        //   literal kBuiltinCallBlockDensityMarker , caller , block ,
        //   normalized_count
        rt::scoped!(string, token = string::new());
        rt::scoped!(string, caller_name = string::new());
        rt::check!(
            !ios::not(rt::virtual_base_const::<istream, ios>(
                getline_with_dlm(line_stream as *mut istream, &raw mut caller_name, b',' as i8),
                -3
            )),
            v8_fatal,
            c"std::getline(line_stream, caller_name, ',')"
        );
        let mut caller_id = *UnorderedMapI32String::index_copy_5(name2id, &raw const caller_name);
        let profiler = BuiltinsCallGraph::get();
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        rt::check!(
            !ios::not(rt::virtual_base_const::<istream, ios>(
                getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3
            )),
            v8_fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let block_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as i32;
        check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            c"errno == 0 && end != token.c_str()"
        );
        rt::check!(
            !ios::not(rt::virtual_base_const::<istream, ios>(
                getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3
            )),
            v8_fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let normalized_count = strtoul(string::c_str(&raw const token), &raw mut end, 0) as i32;
        check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            c"errno == 0 && end != token.c_str()"
        );
        check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
        let block_callees = BuiltinsCallGraph::get_builtin_callees(profiler, caller_id);
        if !block_callees.is_null() {
            let mut outgoing_prob: i32 = 0;
            let mut incoming_prob: i32 = 0;
            let mut callee_density: i32 = 0;
            check_4!(
                UnorderedMapU32Builtin::count_builtin_2(&raw const (*this).builtin_density_map, &raw const caller_id),
                c"builtin_density_map_.count(caller_id)"
            );
            let caller_density =
                *UnorderedMapU32Builtin::at_mut_builtin(&raw mut (*this).builtin_density_map, &raw const caller_id)
                    as i32;
            // TODO(v8:13938): Remove the below if check when we just store
            // interesting blocks (contain call other builtins) execution count into
            // profiling file.
            if UnorderedMapBuiltin::count(block_callees, &raw const block_id) != 0 {
                // If the line of block density make sense (means it contain call to
                // other builtins in this block).
                let range = UnorderedMapBuiltin::at(block_callees, &raw const block_id);
                let mut begin = SetI32Allocator::begin_2(range);
                let end_2 = SetI32Allocator::end_2(range);
                while ne_tree_const_iterator::<Builtin, __tree_node_2<i32>>(begin, end_2) {
                    let callee_id =
                        __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<Builtin>(&raw const begin);
                    if caller_density != 0 {
                        outgoing_prob = rt::div(normalized_count.wrapping_mul(100), caller_density);
                    } else {
                        // If the caller density was normalized as 0 but the block density
                        // was not, we set caller prob as 100, otherwise it's 0. Because in
                        // the normalization, we may loss fidelity.
                        // For example, a caller was executed 8 times, but after
                        // normalization, it may be 0 time. At that time, if the
                        // normalized_count of this block (it may be a loop body) is a
                        // positive number, we could think normalized_count is bigger than the
                        // execution count of caller, hence we set it as 100, otherwise it's
                        // smaller than execution count of caller, we could set it as 0.
                        outgoing_prob = if normalized_count != 0 { 100 } else { 0 };
                    }
                    if UnorderedMapU32Builtin::count_builtin_2(&raw const (*this).builtin_density_map, callee_id) != 0 {
                        callee_density =
                            *UnorderedMapU32Builtin::at_mut_builtin(&raw mut (*this).builtin_density_map, callee_id)
                                as i32;
                        if callee_density != 0 {
                            incoming_prob = rt::div(normalized_count.wrapping_mul(100), callee_density);
                        } else {
                            // Same as caller prob when callee density exists but is 0.
                            incoming_prob = if normalized_count != 0 { 100 } else { 0 };
                        }
                    } else {
                        // If callee_density does not exist, it means the callee was not
                        // compiled by TurboFan or execution count is too small (0 after
                        // normalization), we couldn't get the callee count, so we set it as
                        // -1. In that case we could avoid merging this callee builtin into
                        // any other cluster.
                        incoming_prob = -1;
                    }
                    let mut probs = CallProbability::new(incoming_prob, outgoing_prob);
                    if UnorderedMapCallProbabilities::count_builtin(&raw const (*this).call_graph, &raw const caller_id)
                        == 0
                    {
                        UnorderedMapCallProbabilities::emplace_unordered_map(
                            &raw mut (*this).call_graph,
                            &raw mut caller_id,
                            &mut rt::scoped(CallProbabilities::new()).0,
                        );
                    }
                    let call_probs = UnorderedMapCallProbabilities::at_mut_builtin(
                        &raw mut (*this).call_graph,
                        &raw const caller_id,
                    );
                    CallProbabilities::emplace::<
                        *const Builtin,
                        *mut CallProbability,
                        *const Builtin,
                        *mut CallProbability,
                        Builtin,
                        CallProbability,
                    >(call_probs, callee_id, &raw mut probs);
                    __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut begin);
                }
            }
        }
        check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
    }

    pub unsafe fn process_builtin_density_line_info(
        this: *mut Self,
        line_stream: *mut istringstream,
        name2id: *mut UnorderedMapI32String,
    ) {
        // Any line starting with kBuiltinDensityMarker is normalized execution count
        // for block 0 of a builtin, we take it as density of this builtin. The format
        // is:
        //   literal kBuiltinDensityMarker , builtin_name , density
        rt::scoped!(string, token = string::new());
        rt::scoped!(string, builtin_name = string::new());
        rt::check!(
            !ios::not(rt::virtual_base_const::<istream, ios>(
                getline_with_dlm(line_stream as *mut istream, &raw mut builtin_name, b',' as i8),
                -3
            )),
            v8_fatal,
            c"std::getline(line_stream, builtin_name, ',')"
        );
        getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8);
        check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        let mut density = strtol(string::c_str(&raw const token), &raw mut end, 0) as i32;
        check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            c"errno == 0 && end != token.c_str()"
        );
        let mut builtin_id = *UnorderedMapI32String::index_copy_5(name2id, &raw const builtin_name);
        UnorderedMapU32Builtin::emplace_builtin::<i32, i32>(
            &raw mut (*this).builtin_density_map,
            &raw mut builtin_id,
            &raw mut density,
        );
    }

    pub unsafe fn initialize_call_graph(
        this: *mut Self,
        profiling_file: *const i8,
        size: *const vector<u32, allocator<u32>>,
    ) {
        rt::object!(file = ifstream::construct_with_s(profiling_file, ios_base::IN));
        check_with_msg!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), c"Can't read log file");
        rt::scoped!(UnorderedMapI32String, name2id = UnorderedMapI32String::new());
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            {
                rt::scoped!(string, name = string::with_s(Builtins::name(i), rt::zeroed!(allocator<i8>)));
                UnorderedMapI32String::emplace::<
                    *mut string,
                    *mut Builtin,
                    *mut string,
                    *mut Builtin,
                    *mut string,
                    *mut Builtin,
                >(&raw mut name2id, &raw mut name, &raw mut i);
                vector::<u32, allocator<u32>>::push_back_copy(
                    &raw mut (*this).builtin_size,
                    *vector::<u32, allocator<u32>>::at(size, i as u32 as usize),
                );
            }
            inc(&raw mut i);
        }
        {
            rt::scoped!(string, line = string::new());
            while ios::to_bool(rt::virtual_base_const::<istream, ios>(getline(file as *mut istream, &raw mut line), -3))
            {
                rt::scoped!(string, token = string::new());
                rt::object!(line_stream = istringstream::construct_copy(&raw const line, ios_base::IN));
                // We must put lines start with kBuiltinDensityMarker before lines start
                // with kBuiltinCallBlockDensityMarker, because we have to density to
                // calculate call prob.
                if ios::not(rt::virtual_base_const::<istream, ios>(
                    getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                    -3,
                )) {
                    continue;
                }
                if crate::lib::string::eq(&raw const token, &raw const (*this).builtin_call_block_density_marker) {
                    Self::process_block_count_line_info(this, line_stream, &raw mut name2id);
                } else if crate::lib::string::eq(&raw const token, &raw const (*this).builtin_density_marker) {
                    Self::process_builtin_density_line_info(this, line_stream, &raw mut name2id);
                }
            }
        }
    }

    pub unsafe fn sort_builtins(
        ret: *mut vector<i32, allocator<i32>>,
        this: *mut Self,
        profiling_file: *const i8,
        builtin_size: *const vector<u32, allocator<u32>>,
    ) {
        Self::initialize_call_graph(this, profiling_file, builtin_size);
        // Step 1: initialization.
        Self::initialize_clusters(this);
        // Step 2: Merge best predecessors.
        Self::merge_best_predecessors(this);
        // Step 3: Sort clusters again.
        Self::sort_clusters(this);
        rt::scoped!(UnorderedSetI32EqualTo, processed_builtins = UnorderedSetI32EqualTo::new());
        *ret = vector::<i32, allocator<i32>>::new();
        let _builtin_order = rt::guard(ret);
        // For functions in the sorted cluster from step 3.
        let mut i: usize = 0;
        while i < vector::<*mut Cluster, allocator<*mut Cluster>>::size(&raw const (*this).clusters) {
            let cls = *vector::<*mut Cluster, allocator<*mut Cluster>>::at_mut(&raw mut (*this).clusters, i);
            let mut j: usize = 0;
            while j < vector::<i32, allocator<i32>>::size(&raw const (*cls).targets) {
                let builtin = *vector::<i32, allocator<i32>>::index_mut(&raw mut (*cls).targets, j);
                check!(
                    add_builtin_if_not_processed(builtin, ret, &raw mut processed_builtins),
                    c"AddBuiltinIfNotProcessed(builtin, builtin_order, processed_builtins)"
                );
                j += 1;
            }
            i += 1;
        }
        // For the remaining builtins.
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            add_builtin_if_not_processed(i, ret, &raw mut processed_builtins);
            inc(&raw mut i);
        }
        core::mem::forget(_builtin_order);
    }
}
