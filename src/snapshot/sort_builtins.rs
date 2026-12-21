// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/sort-builtins.cc, src/snapshot/sort-builtins.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::istream::{getline, getline_with_dlm, istream};
use crate::imports::{__errno_location, strtol, strtoul};
use crate::include::v8_internal::MB;
use crate::lib::algorithm::{__unwrap_iter_impl, remove_if, sort_with_comp_2};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::unordered_map::{
    BuiltinClusterMap, CallProbabilities, UnorderedMapCallProbabilities, UnorderedMapI32String, UnorderedMapU32Builtin,
    eq,
};
use crate::lib::unordered_set::UnorderedSetBuiltin;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_4, check_eq_3, check_with_msg, v8_fatal};
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use rt::{Place as _, Ptr, Text as _};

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
    pub clusters: vector<Ptr<Cluster>, allocator<Ptr<Cluster>>>,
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
    unsafe fn destroy(this: *mut BuiltinsSorter) { BuiltinsSorter::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cluster {
    /// Max initialized density was normalized as 10000.
    pub density: u32,
    /// Size of the cluster in bytes.
    pub size: u32,
    pub targets: vector<i32, allocator<i32>>,
    pub sorter: Ptr<BuiltinsSorter>,
}

impl Cluster {
    #[inline]
    pub unsafe fn destroy(&self) { self.targets.destroy(); }

    pub unsafe fn construct(&self, density: u32, size: u32, target: Builtin, sorter: Ptr<BuiltinsSorter>) {
        self.m().density = density;
        self.m().size = size;
        self.m().targets = vector::<i32, allocator<i32>>::new();
        self.m().sorter = sorter;
        check_4!(self.size, c"size_");
        self.targets.push_back_copy(target);
        *self.sorter.builtin_cluster_map.index_copy_2(target.p()).m() = self.p();
    }
}

impl BuiltinsSorter {
    pub unsafe fn construct(&self) {
        self.m().min_edge_probability_threshold = 10;
        self.m().max_cluster_size = (1 * MB) as u32;
        self.m().max_density_decrease_threshold = 8;
        self.m().builtin_call_block_density_marker = string::with_value(c"block_count".p(), rt::zeroed!(allocator<i8>));
        self.m().builtin_density_marker = string::with_value(c"builtin_count".p(), rt::zeroed!(allocator<i8>));
        self.m().clusters = vector::<Ptr<Cluster>, allocator<Ptr<Cluster>>>::new();
        self.m().builtin_density_order = vector::<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>::new();
        self.m().call_graph = UnorderedMapCallProbabilities::new();
        self.m().builtin_density_map = UnorderedMapU32Builtin::new();
        self.m().builtin_size = vector::<u32, allocator<u32>>::new();
        self.m().builtin_cluster_map = BuiltinClusterMap::new();
    }

    pub unsafe fn destroy(&self) {
        for cls in rt::values(self.clusters.begin_mut().__i, self.clusters.end_mut().__i) {
            if !cls.is_null() {
                cls.destroy();
                rt::operator_delete(cls.cast::<rt::c_void>());
            }
        }
        self.builtin_cluster_map.destroy_2();
        self.builtin_size.destroy();
        self.builtin_density_map.destroy_2();
        self.call_graph.destroy();
        self.builtin_density_order.destroy();
        self.clusters.destroy();
        self.builtin_density_marker.destroy();
        self.builtin_call_block_density_marker.destroy();
    }
}

impl Cluster {
    pub unsafe fn merge(&self, other: Ptr<Self>) {
        for mut builtin in rt::values(other.targets.begin_mut().__i, other.targets.end_mut().__i) {
            self.targets.push_back_copy(builtin);
            self.sorter
                .builtin_cluster_map
                .emplace::<Ptr<Builtin>, Ptr<Self>, Ptr<Self>>(builtin.p(), Ptr::to(&mut { self.p() }));
        }
        self.m().density = rt::div(
            self.time_approximation().wrapping_add(other.time_approximation()),
            self.size.wrapping_add(other.size) as usize,
        ) as u32;
        self.m().size = self.size.wrapping_add(other.size);
        other.m().density = 0;
        other.m().size = 0;
        other.targets.clear();
    }

    pub unsafe fn time_approximation(&self) -> usize { self.size as usize * self.density as usize }
}

impl BuiltinsSorter {
    pub unsafe fn initialize_clusters(&self) {
        let mut i: u32 = 0;
        while i < self.builtin_size.size() as u32 {
            'next: {
                let id = Builtins::FromInt(i as i32);
                let kind = Builtins::KindOf(id);
                if kind == Builtins::ASM || kind == Builtins::CPP {
                    // CHECK there is no data for execution count for non TurboFan compiled
                    // builtin.
                    check_eq_3!(*self.builtin_density_map.index_copy_2(id.p()), 0, c"builtin_density_map_[id] == 0");
                    break 'next;
                }
                let cls = rt::operator_new(size_of::<Cluster>()).cast::<Cluster>();
                cls.construct(
                    *self.builtin_density_map.index_copy_2(id.p()),
                    *self.builtin_size.index_mut(i as usize),
                    id,
                    self.p(),
                );
                self.clusters.push_back_copy(cls);
                self.builtin_density_order
                    .push_back_move(BuiltinDensitySlot::new(*self.builtin_density_map.index_copy_2(id.p()), id));
            }
            i += 1;
        }
        sort_with_comp_2::<
            _,
            BuiltinDensitySlot,
            Ptr<BuiltinDensitySlot>,
            __unwrap_iter_impl<__wrap_iter<Ptr<BuiltinDensitySlot>>>,
        >(
            self.builtin_density_order.begin_mut(),
            self.builtin_density_order.end_mut(),
            |x: BuiltinDensitySlot, y: BuiltinDensitySlot| x.density > y.density,
        );
    }

    pub unsafe fn find_best_predecessor_of(&self, callee: Builtin) -> Builtin {
        let mut best_pred = builtin::NoBuiltinId;
        let mut best_prob: i32 = 0;
        let caller_it = self.call_graph.begin_mut();
        while !eq(caller_it, self.call_graph.end_mut()) {
            'next: {
                let caller = caller_it.first;
                let callees_prob = caller_it.second.p();
                if callees_prob.count(callee.p()) > 0 {
                    let incoming_prob = callees_prob.at_2(callee.p()).incoming;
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
                if best_prob < self.min_edge_probability_threshold || best_pred == builtin::NoBuiltinId {
                    break 'next;
                }
                let pred_cls = *self.builtin_cluster_map.index_copy_2(best_pred.p());
                let succ_cls = *self.builtin_cluster_map.index_copy_2(callee.p());
                // Don't merge if the caller and callee are already in same cluster.
                if pred_cls == succ_cls {
                    break 'next;
                }
                // Don't merge clusters if the combined size is too big.
                if pred_cls.size.wrapping_add(succ_cls.size) > self.max_cluster_size {
                    break 'next;
                }
                if pred_cls.density == 0 {
                    // Some density of cluster after normalized may be 0, in that case we dont
                    // merge them.
                    break 'next;
                }
                check_4!(pred_cls.size, c"predCls->size_");
                let new_density = rt::div(
                    pred_cls.time_approximation().wrapping_add(succ_cls.time_approximation()),
                    pred_cls.size.wrapping_add(succ_cls.size) as usize,
                ) as u32;
                // Don't merge clusters if the new merged density is lower too many times
                // than current cluster, to avoid a huge dropping in cluster density, it
                // will harm locality of builtins.
                if rt::div(pred_cls.density, self.max_density_decrease_threshold) > new_density {}
            }
            caller_it.post_inc(0);
        }
        best_pred
    }

    pub unsafe fn merge_best_predecessors(&self) {
        let mut i: usize = 0;
        while i < self.builtin_density_order.size() {
            let id = self.builtin_density_order.index_mut(i).builtin;
            let succ_cluster = *self.builtin_cluster_map.index_copy_2(id.p());
            let best_pred = self.find_best_predecessor_of(id);
            if best_pred != builtin::NoBuiltinId {
                let pred_cluster = *self.builtin_cluster_map.index_copy_2(best_pred.p());
                pred_cluster.merge(succ_cluster);
            }
            i += 1;
        }
    }

    pub unsafe fn sort_clusters(&self) {
        sort_with_comp_2::<_, Ptr<Cluster>, Ptr<Ptr<Cluster>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<Cluster>>>>>(
            self.clusters.begin_mut(),
            self.clusters.end_mut(),
            |x: Ptr<Cluster>, y: Ptr<Cluster>| x.density > y.density,
        );
        self.clusters.erase_wrap_iter(
            __wrap_iter::from_ptr(remove_if(self.clusters.begin_mut(), self.clusters.end_mut(), |x: Ptr<Cluster>| {
                x.targets.empty()
            })),
            __wrap_iter::from_ptr(self.clusters.end_mut()),
        );
    }
}

pub unsafe fn add_builtin_if_not_processed(
    mut builtin: Builtin,
    order: Ptr<vector<i32, allocator<i32>>>,
    processed_builtins: Ptr<UnorderedSetBuiltin>,
) -> bool {
    if processed_builtins.count_builtin(builtin.p()) == 0 {
        order.push_back_copy(builtin);
        processed_builtins.emplace_builtin(builtin.p());
        return true;
    }
    false
}

impl BuiltinsSorter {
    pub unsafe fn process_block_count_line_info(
        &self,
        line_stream: Ptr<istringstream>,
        name2id: Ptr<UnorderedMapI32String>,
    ) {
        // Any line starting with kBuiltinCallBlockDensityMarker is a normalized
        // execution count of block with call. The format is:
        //   literal kBuiltinCallBlockDensityMarker , caller , block ,
        //   normalized_count
        rt::scoped!(string, token = string::new());
        rt::scoped!(string, caller_name = string::new());
        rt::check!(
            !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), caller_name.p(), b',' as i8), -3)
                .not(),
            v8_fatal,
            c"std::getline(line_stream, caller_name, ',')"
        );
        let mut caller_id = *name2id.index_copy_string(caller_name.p());
        let profiler = BuiltinsCallGraph::get();
        let mut end: Ptr<i8> = Ptr::null();
        *__errno_location() = 0;
        rt::check!(
            !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3).not(),
            v8_fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let block_id = strtoul(token.c_str().raw(), end.p().raw(), 0) as i32;
        check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
        rt::check!(
            !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3).not(),
            v8_fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let normalized_count = strtoul(token.c_str().raw(), end.p().raw(), 0) as i32;
        check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
        check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
        let block_callees = profiler.get_builtin_callees(caller_id);
        if !block_callees.is_null() {
            let mut outgoing_prob: i32 = 0;
            let mut incoming_prob: i32 = 0;
            let mut callee_density: i32 = 0;
            check_4!(self.builtin_density_map.count(caller_id.p()), c"builtin_density_map_.count(caller_id)");
            let caller_density = *self.builtin_density_map.at_mut_builtin(caller_id.p()) as i32;
            // TODO(v8:13938): Remove the below if check when we just store
            // interesting blocks (contain call other builtins) execution count into
            // profiling file.
            if block_callees.count_2(block_id.p()) != 0 {
                // If the line of block density make sense (means it contain call to
                // other builtins in this block).
                let range = block_callees.at(block_id.p());
                let begin = range.begin_2();
                let end_2 = range.end_2();
                while ne_tree_const_iterator(begin, end_2) {
                    let callee_id = begin.deref();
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
                    if self.builtin_density_map.count(callee_id) != 0 {
                        callee_density = *self.builtin_density_map.at_mut_builtin(callee_id) as i32;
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
                    if self.call_graph.count_2(caller_id.p()) == 0 {
                        self.call_graph
                            .emplace_ref(caller_id.p(), Ptr::to(&mut rt::scoped(CallProbabilities::new()).0));
                    }
                    let call_probs = self.call_graph.at_mut(caller_id.p());
                    call_probs.emplace::<Ptr<Builtin>, Ptr<CallProbability>, CallProbability>(callee_id, probs.p());
                    begin.inc();
                }
            }
        }
        check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
    }

    pub unsafe fn process_builtin_density_line_info(
        &self,
        line_stream: Ptr<istringstream>,
        name2id: Ptr<UnorderedMapI32String>,
    ) {
        // Any line starting with kBuiltinDensityMarker is normalized execution count
        // for block 0 of a builtin, we take it as density of this builtin. The format
        // is:
        //   literal kBuiltinDensityMarker , builtin_name , density
        rt::scoped!(string, token = string::new());
        rt::scoped!(string, builtin_name = string::new());
        rt::check!(
            !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), builtin_name.p(), b',' as i8), -3)
                .not(),
            v8_fatal,
            c"std::getline(line_stream, builtin_name, ',')"
        );
        getline_with_dlm(line_stream.cast(), token.p(), b',' as i8);
        check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
        let mut end: Ptr<i8> = Ptr::null();
        *__errno_location() = 0;
        let mut density = strtol(token.c_str().raw(), end.p().raw(), 0) as i32;
        check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
        let mut builtin_id = *name2id.index_copy_string(builtin_name.p());
        self.builtin_density_map.emplace::<Ptr<Builtin>, Ptr<i32>, i32>(builtin_id.p(), density.p());
    }

    pub unsafe fn initialize_call_graph(&self, profiling_file: Ptr<i8>, size: Ptr<vector<u32, allocator<u32>>>) {
        rt::object!(file = ifstream::construct_with_value(profiling_file, ios_base::IN));
        check_with_msg!(rt::virtual_base::<ifstream, ios>(file, -3).good(), c"Can't read log file");
        rt::scoped!(UnorderedMapI32String, name2id = UnorderedMapI32String::new());
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            {
                rt::scoped!(string, name = string::with_value(Builtins::name(i), rt::zeroed!(allocator<i8>)));
                name2id.emplace_string_ref(name.p(), i.p());
                self.builtin_size.push_back_copy(*size.at(i as u32 as usize));
            }
            inc(i.p());
        }
        rt::scoped!(string, line = string::new());
        while rt::virtual_base::<istream, ios>(getline(file.cast(), line.p()), -3).to_bool() {
            rt::scoped!(string, token = string::new());
            rt::object!(line_stream = istringstream::construct_copy(line.p(), ios_base::IN));
            // We must put lines start with kBuiltinDensityMarker before lines start
            // with kBuiltinCallBlockDensityMarker, because we have to density to
            // calculate call prob.
            if rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3).not() {
                continue;
            }
            if crate::lib::string::eq(token.p(), self.builtin_call_block_density_marker.p()) {
                self.process_block_count_line_info(line_stream, name2id.p());
            } else if crate::lib::string::eq(token.p(), self.builtin_density_marker.p()) {
                self.process_builtin_density_line_info(line_stream, name2id.p());
            }
        }
    }

    pub unsafe fn sort_builtins(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        profiling_file: Ptr<i8>,
        builtin_size: Ptr<vector<u32, allocator<u32>>>,
    ) {
        self.initialize_call_graph(profiling_file, builtin_size);
        // Step 1: initialization.
        self.initialize_clusters();
        // Step 2: Merge best predecessors.
        self.merge_best_predecessors();
        // Step 3: Sort clusters again.
        self.sort_clusters();
        rt::scoped!(UnorderedSetBuiltin, processed_builtins = UnorderedSetBuiltin::new());
        *ret.m() = vector::new();
        let _builtin_order = rt::guard(ret);
        // For functions in the sorted cluster from step 3.
        let mut i: usize = 0;
        while i < self.clusters.size() {
            let cls = *self.clusters.at_mut(i);
            let mut j: usize = 0;
            while j < cls.targets.size() {
                let builtin = *cls.targets.index_mut(j);
                check!(
                    add_builtin_if_not_processed(builtin, ret, processed_builtins.p()),
                    c"AddBuiltinIfNotProcessed(builtin, builtin_order, processed_builtins)"
                );
                j += 1;
            }
            i += 1;
        }
        // For the remaining builtins.
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            add_builtin_if_not_processed(i, ret, processed_builtins.p());
            inc(i.p());
        }
        core::mem::forget(_builtin_order);
    }
}
