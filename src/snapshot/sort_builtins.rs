// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/sort-builtins.cc, src/snapshot/sort-builtins.h

use crate::builtin_definitions::builtin;
use crate::imports::{__errno_location, strtol, strtoul};
use crate::include::v8_internal::MB;
use crate::lib::__algorithm::sort::{sort_0423, sort_e1ea};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins, op_inc};
use crate::src::copies::base::logging::CmpEQImpl_u32_i32;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_5508;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Cluster_ptr_ptr;
use crate::src::copies::lib::__tree::{__tree_const_iterator_Builtin_9e1f, op_ne___tree_const_iterator_Builtin_9e1f_ref};
use crate::src::copies::lib::__vector::vector::{vector_Builtin, vector_BuiltinDensitySlot, vector_Cluster_ptr, vector_u32};
use crate::src::copies::lib::set::set_Builtin;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::copies::lib::unordered_map::{
    CallProbabilities, __hash_map_iterator_49b6, op_eq___hash_map_iterator_49b6_ref,
    unordered_map_Builtin_CallProbabilities, unordered_map_Builtin_Cluster_ptr, unordered_map_Builtin_u32,
    unordered_map_i32_set_Builtin, unordered_map_string_Builtin,
};
use crate::src::copies::lib::unordered_set::unordered_set_Builtin;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;

impl Cluster {
    pub unsafe fn ctor(this: *mut Self, density: u32, size: u32, target: Builtin, sorter: *mut BuiltinsSorter) {
        (*this).density_ = density;
        (*this).size_ = size;
        (*this).targets_ = vector_Builtin::new();
        (*this).sorter_ = sorter;
        rt::check!((*this).size_ != 0, V8_Fatal, c"size_");
        vector_Builtin::push_back(&raw mut (*this).targets_, &raw const target);
        *unordered_map_Builtin_Cluster_ptr::op_index(
            &raw mut (*(*this).sorter_).builtin_cluster_map_,
            &raw const target,
        ) = this;
    }
}

impl BuiltinsSorter {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).kMinEdgeProbabilityThreshold = 10;
        (*this).kMaxClusterSize = (1 * MB) as u32;
        (*this).kMaxDensityDecreaseThreshold = 8;
        string::ctor_0(
            &raw mut (*this).kBuiltinCallBlockDensityMarker,
            c"block_count".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        string::ctor_0(&raw mut (*this).kBuiltinDensityMarker, c"builtin_count".as_ptr(), rt::zeroed!(allocator_i8));
        (*this).clusters_ = vector_Cluster_ptr::new();
        (*this).builtin_density_order_ = vector_BuiltinDensitySlot::new();
        (*this).call_graph_ = unordered_map_Builtin_CallProbabilities::new();
        (*this).builtin_density_map_ = unordered_map_Builtin_u32::new();
        (*this).builtin_size_ = vector_u32::new();
        (*this).builtin_cluster_map_ = unordered_map_Builtin_Cluster_ptr::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        for cls in rt::values(
            vector_Cluster_ptr::begin(&raw mut (*this).clusters_).__i_,
            vector_Cluster_ptr::end(&raw mut (*this).clusters_).__i_,
        ) {
            if !cls.is_null() {
                Cluster::dtor(cls);
                rt::operator_delete(cls as *mut rt::c_void);
            }
        }
        unordered_map_Builtin_Cluster_ptr::dtor(&raw mut (*this).builtin_cluster_map_);
        vector_u32::dtor(&raw mut (*this).builtin_size_);
        unordered_map_Builtin_u32::dtor(&raw mut (*this).builtin_density_map_);
        unordered_map_Builtin_CallProbabilities::dtor(&raw mut (*this).call_graph_);
        vector_BuiltinDensitySlot::dtor(&raw mut (*this).builtin_density_order_);
        vector_Cluster_ptr::dtor(&raw mut (*this).clusters_);
        string::dtor(&raw mut (*this).kBuiltinDensityMarker);
        string::dtor(&raw mut (*this).kBuiltinCallBlockDensityMarker);
    }
}

impl Cluster {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        let range_1: *mut vector_Builtin = &raw mut (*other).targets_;
        for mut builtin in rt::values(vector_Builtin::begin(range_1).__i_, vector_Builtin::end(range_1).__i_) {
            vector_Builtin::push_back(&raw mut (*this).targets_, &raw const builtin);
            unordered_map_Builtin_Cluster_ptr::emplace_Builtin_ref_Cluster_ptr(
                &raw mut (*(*this).sorter_).builtin_cluster_map_,
                &raw mut builtin,
                &mut { this },
            );
        }
        (*this).density_ = rt::div(
            Self::time_approximation(this).wrapping_add(Self::time_approximation(other)),
            (*this).size_.wrapping_add((*other).size_) as usize,
        ) as u32;
        (*this).size_ = (*this).size_.wrapping_add((*other).size_);
        (*other).density_ = 0;
        (*other).size_ = 0;
        vector_Builtin::clear(&raw mut (*other).targets_);
    }

    pub unsafe fn time_approximation(this: *mut Self) -> usize {
        ((*this).size_ as usize).wrapping_mul((*this).density_ as usize)
    }
}

impl BuiltinsSorter {
    pub unsafe fn InitializeClusters(this: *mut Self) {
        let mut i: u32 = 0;
        while i < vector_u32::size(&raw const (*this).builtin_size_) as u32 {
            'next: {
                let id = Builtins::FromInt(i as i32);
                let kind = Builtins::KindOf(id);
                if kind as i32 == Builtins::ASM as i32 || kind as i32 == Builtins::CPP as i32 {
                    let _cmp = CmpEQImpl_u32_i32(
                        *unordered_map_Builtin_u32::op_index(&raw mut (*this).builtin_density_map_, &raw const id),
                        0,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builtin_density_map_[id] == 0");
                    break 'next;
                }
                let cls: *mut Cluster = rt::operator_new(size_of::<Cluster>()) as *mut Cluster;
                Cluster::ctor(
                    cls,
                    *unordered_map_Builtin_u32::op_index(&raw mut (*this).builtin_density_map_, &raw const id),
                    *vector_u32::op_index(&raw mut (*this).builtin_size_, i as usize),
                    id,
                    this,
                );
                vector_Cluster_ptr::push_back(&raw mut (*this).clusters_, &raw const cls);
                vector_BuiltinDensitySlot::push_back(
                    &raw mut (*this).builtin_density_order_,
                    &mut BuiltinsSorter_BuiltinDensitySlot::new(
                        *unordered_map_Builtin_u32::op_index(&raw mut (*this).builtin_density_map_, &raw const id),
                        id,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        sort_e1ea(
            vector_BuiltinDensitySlot::begin(&raw mut (*this).builtin_density_order_),
            vector_BuiltinDensitySlot::end(&raw mut (*this).builtin_density_order_),
            BuiltinsSorter_InitializeClusters_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter_InitializeClusters_Lambda {
    pub _empty: u8,
}

impl BuiltinsSorter_InitializeClusters_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        x: BuiltinsSorter_BuiltinDensitySlot,
        y: BuiltinsSorter_BuiltinDensitySlot,
    ) -> bool {
        x.density_ > y.density_
    }
}

impl BuiltinsSorter {
    pub unsafe fn FindBestPredecessorOf(this: *mut Self, callee: Builtin) -> Builtin {
        let mut bestPred: Builtin = builtin::NoBuiltinId;
        let mut bestProb: i32 = 0;
        let mut caller_it = unordered_map_Builtin_CallProbabilities::begin(&raw mut (*this).call_graph_);
        while !op_eq___hash_map_iterator_49b6_ref(
            caller_it,
            unordered_map_Builtin_CallProbabilities::end(&raw mut (*this).call_graph_),
        ) {
            'next: {
                let caller = (*caller_it.op_arrow()).first;
                let callees_prob: *const CallProbabilities = &raw const (*caller_it.op_arrow()).second;
                if CallProbabilities::count(callees_prob, &raw const callee) > 0 {
                    let incoming_prob = (*CallProbabilities::at(callees_prob, &raw const callee)).incoming_;
                    if incoming_prob == -1 {
                        // We dont want to merge any cluster with -1 prob, because it means it's
                        // either a non TurboFan compiled builtin or its execution count too
                        // small.
                        break 'next;
                    }
                    if bestPred == builtin::NoBuiltinId || incoming_prob > bestProb {
                        bestPred = caller;
                        bestProb = incoming_prob;
                    }
                }
                if bestProb < (*this).kMinEdgeProbabilityThreshold || bestPred == builtin::NoBuiltinId {
                    break 'next;
                }
                let predCls = *unordered_map_Builtin_Cluster_ptr::op_index(
                    &raw mut (*this).builtin_cluster_map_,
                    &raw const bestPred,
                );
                let succCls = *unordered_map_Builtin_Cluster_ptr::op_index(
                    &raw mut (*this).builtin_cluster_map_,
                    &raw const callee,
                );
                // Don't merge if the caller and callee are already in same cluster.
                if predCls == succCls {
                    break 'next;
                }
                // Don't merge clusters if the combined size is too big.
                if (*predCls).size_.wrapping_add((*succCls).size_) > (*this).kMaxClusterSize {
                    break 'next;
                }
                if (*predCls).density_ == 0 {
                    // Some density of cluster after normalized may be 0, in that case we dont
                    // merge them.
                    break 'next;
                }
                rt::check!((*predCls).size_ != 0, V8_Fatal, c"predCls->size_");
                let new_density = rt::div(
                    Cluster::time_approximation(predCls).wrapping_add(Cluster::time_approximation(succCls)),
                    (*predCls).size_.wrapping_add((*succCls).size_) as usize,
                ) as u32;
                // Don't merge clusters if the new merged density is lower too many times
                // than current cluster, to avoid a huge dropping in cluster density, it
                // will harm locality of builtins.
                if rt::div((*predCls).density_, (*this).kMaxDensityDecreaseThreshold) > new_density {}
            }
            __hash_map_iterator_49b6::op_post_inc(&raw mut caller_it, 0);
        }
        bestPred
    }

    pub unsafe fn MergeBestPredecessors(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_BuiltinDensitySlot::size(&raw const (*this).builtin_density_order_) {
            let id = (*vector_BuiltinDensitySlot::op_index(&raw mut (*this).builtin_density_order_, i)).builtin_;
            let succ_cluster =
                *unordered_map_Builtin_Cluster_ptr::op_index(&raw mut (*this).builtin_cluster_map_, &raw const id);
            let bestPred = Self::FindBestPredecessorOf(this, id);
            if bestPred != builtin::NoBuiltinId {
                let pred_cluster = *unordered_map_Builtin_Cluster_ptr::op_index(
                    &raw mut (*this).builtin_cluster_map_,
                    &raw const bestPred,
                );
                Cluster::Merge(pred_cluster, succ_cluster);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SortClusters(this: *mut Self) {
        sort_0423(
            vector_Cluster_ptr::begin(&raw mut (*this).clusters_),
            vector_Cluster_ptr::end(&raw mut (*this).clusters_),
            BuiltinsSorter_SortClusters_Lambda_144 { _empty: 0 },
        );
        vector_Cluster_ptr::erase(
            &raw mut (*this).clusters_,
            __wrap_iter_const_Cluster_ptr_ptr::new_Cluster_ptr_ptr_0(remove_if_5508(
                vector_Cluster_ptr::begin(&raw mut (*this).clusters_),
                vector_Cluster_ptr::end(&raw mut (*this).clusters_),
                BuiltinsSorter_SortClusters_Lambda_150 { _empty: 0 },
            )),
            __wrap_iter_const_Cluster_ptr_ptr::new_Cluster_ptr_ptr_0(vector_Cluster_ptr::end(
                &raw mut (*this).clusters_,
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter_SortClusters_Lambda_144 {
    pub _empty: u8,
}

impl BuiltinsSorter_SortClusters_Lambda_144 {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const Cluster, y: *const Cluster) -> bool {
        (*x).density_ > (*y).density_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter_SortClusters_Lambda_150 {
    pub _empty: u8,
}

impl BuiltinsSorter_SortClusters_Lambda_150 {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const Cluster) -> bool { vector_Builtin::empty(&raw const (*x).targets_) }
}

pub unsafe fn AddBuiltinIfNotProcessed(
    mut builtin: Builtin,
    order: *mut vector_Builtin,
    processed_builtins: *mut unordered_set_Builtin,
) -> bool {
    if unordered_set_Builtin::count(processed_builtins, &raw const builtin) == 0 {
        vector_Builtin::push_back(order, &raw const builtin);
        unordered_set_Builtin::emplace_Builtin_ref(processed_builtins, &raw mut builtin);
        return true;
    }
    false
}

impl BuiltinsSorter {
    pub unsafe fn ProcessBlockCountLineInfo(
        this: *mut Self,
        line_stream: *mut istringstream,
        name2id: *mut unordered_map_string_Builtin,
    ) {
        // Any line starting with kBuiltinCallBlockDensityMarker is a normalized
        // execution count of block with call. The format is:
        //   literal kBuiltinCallBlockDensityMarker , caller , block ,
        //   normalized_count
        let mut token = rt::room!(string);
        string::ctor(&raw mut token);
        let _token = rt::guard(&raw mut token);
        let mut caller_name = rt::room!(string);
        string::ctor(&raw mut caller_name);
        let _caller_name = rt::guard(&raw mut caller_name);
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(
                    line_stream as *mut istream,
                    &raw mut caller_name,
                    b',' as i8
                ),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, caller_name, ',')"
        );
        let mut caller_id = *unordered_map_string_Builtin::op_index(name2id, &raw const caller_name);
        let profiler = BuiltinsCallGraph::Get();
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let block_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            V8_Fatal,
            c"errno == 0 && end != token.c_str()"
        );
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let normalized_count = strtoul(string::c_str(&raw const token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            V8_Fatal,
            c"errno == 0 && end != token.c_str()"
        );
        rt::check!(
            ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
            V8_Fatal,
            c"line_stream.eof()"
        );
        let block_callees = BuiltinsCallGraph::GetBuiltinCallees(profiler, caller_id);
        if !block_callees.is_null() {
            let mut outgoing_prob: i32 = 0;
            let mut incoming_prob: i32 = 0;
            let mut callee_density: i32 = 0;
            rt::check!(
                unordered_map_Builtin_u32::count(&raw const (*this).builtin_density_map_, &raw const caller_id) != 0,
                V8_Fatal,
                c"builtin_density_map_.count(caller_id)"
            );
            let caller_density: i32 =
                *unordered_map_Builtin_u32::at(&raw mut (*this).builtin_density_map_, &raw const caller_id) as i32;
            // TODO(v8:13938): Remove the below if check when we just store
            // interesting blocks (contain call other builtins) execution count into
            // profiling file.
            if unordered_map_i32_set_Builtin::count(block_callees, &raw const block_id) != 0 {
                // If the line of block density make sense (means it contain call to
                // other builtins in this block).
                let range_1: *const set_Builtin =
                    unordered_map_i32_set_Builtin::at_const(block_callees, &raw const block_id);
                let mut begin_1 = set_Builtin::begin(range_1);
                let end_1 = set_Builtin::end(range_1);
                while op_ne___tree_const_iterator_Builtin_9e1f_ref(begin_1, end_1) {
                    let callee_id: *const Builtin = __tree_const_iterator_Builtin_9e1f::op_deref(&raw const begin_1);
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
                    if unordered_map_Builtin_u32::count(&raw const (*this).builtin_density_map_, callee_id) != 0 {
                        callee_density =
                            *unordered_map_Builtin_u32::at(&raw mut (*this).builtin_density_map_, callee_id) as i32;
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
                    if unordered_map_Builtin_CallProbabilities::count(
                        &raw const (*this).call_graph_,
                        &raw const caller_id,
                    ) == 0
                    {
                        unordered_map_Builtin_CallProbabilities::emplace_Builtin_ref_CallProbabilities(
                            &raw mut (*this).call_graph_,
                            &raw mut caller_id,
                            &mut rt::scoped(CallProbabilities::new()).0,
                        );
                    }
                    let call_probs: *mut CallProbabilities =
                        unordered_map_Builtin_CallProbabilities::at(&raw mut (*this).call_graph_, &raw const caller_id);
                    CallProbabilities::emplace_Builtin_ref_CallProbability_ref(call_probs, callee_id, &raw mut probs);
                    __tree_const_iterator_Builtin_9e1f::op_inc(&raw mut begin_1);
                }
            }
        }
        rt::check!(
            ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
            V8_Fatal,
            c"line_stream.eof()"
        );
    }

    pub unsafe fn ProcessBuiltinDensityLineInfo(
        this: *mut Self,
        line_stream: *mut istringstream,
        name2id: *mut unordered_map_string_Builtin,
    ) {
        // Any line starting with kBuiltinDensityMarker is normalized execution count
        // for block 0 of a builtin, we take it as density of this builtin. The format
        // is:
        //   literal kBuiltinDensityMarker , builtin_name , density
        let mut token = rt::room!(string);
        string::ctor(&raw mut token);
        let _token = rt::guard(&raw mut token);
        let mut builtin_name = rt::room!(string);
        string::ctor(&raw mut builtin_name);
        let _builtin_name = rt::guard(&raw mut builtin_name);
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(
                    line_stream as *mut istream,
                    &raw mut builtin_name,
                    b',' as i8
                ),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, builtin_name, ',')"
        );
        getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8);
        rt::check!(
            ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
            V8_Fatal,
            c"line_stream.eof()"
        );
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        let mut density = strtol(string::c_str(&raw const token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
            V8_Fatal,
            c"errno == 0 && end != token.c_str()"
        );
        let mut builtin_id = *unordered_map_string_Builtin::op_index(name2id, &raw const builtin_name);
        unordered_map_Builtin_u32::emplace_Builtin_ref_i32_ref(
            &raw mut (*this).builtin_density_map_,
            &raw mut builtin_id,
            &raw mut density,
        );
    }

    pub unsafe fn InitializeCallGraph(this: *mut Self, profiling_file: *const i8, size: *const vector_u32) {
        rt::large!(file, ifstream);
        ifstream::ctor(file, profiling_file, ios_base::in_);
        let _file = rt::guard(file);
        rt::check!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), V8_Fatal, c"Can't read log file");
        let mut name2id = unordered_map_string_Builtin::new();
        let _name2id = rt::guard(&raw mut name2id);
        let mut i: Builtin = Builtins::kFirst;
        while i <= Builtins::kLast {
            {
                let mut name = rt::room!(string);
                string::ctor_0(&raw mut name, Builtins::name(i), rt::zeroed!(allocator_i8));
                let _name = rt::guard(&raw mut name);
                unordered_map_string_Builtin::emplace_string_ref_Builtin_ref(
                    &raw mut name2id,
                    &raw mut name,
                    &raw mut i,
                );
                vector_u32::__Cr_push_back_u32_ref_333f9(
                    &raw mut (*this).builtin_size_,
                    vector_u32::at(size, i as u32 as usize),
                );
            }
            op_inc(&raw mut i);
        }
        {
            let mut line = rt::room!(string);
            string::ctor(&raw mut line);
            let _line = rt::guard(&raw mut line);
            while ios::to_bool(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8(file as *mut istream, &raw mut line),
                -3,
            )) {
                let mut token = rt::room!(string);
                string::ctor(&raw mut token);
                let _token = rt::guard(&raw mut token);
                rt::large!(line_stream, istringstream);
                istringstream::__Cr_ctor_string_ref_u32_1dc80(line_stream, &raw const line, ios_base::in_);
                let _line_stream = rt::guard(line_stream);
                // We must put lines start with kBuiltinDensityMarker before lines start
                // with kBuiltinCallBlockDensityMarker, because we have to density to
                // calculate call prob.
                if ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                    getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8),
                    -3,
                )) {
                    continue;
                }
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const token,
                    &raw const (*this).kBuiltinCallBlockDensityMarker,
                ) {
                    Self::ProcessBlockCountLineInfo(this, line_stream, &raw mut name2id);
                } else if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const token,
                    &raw const (*this).kBuiltinDensityMarker,
                ) {
                    Self::ProcessBuiltinDensityLineInfo(this, line_stream, &raw mut name2id);
                }
            }
        }
    }

    pub unsafe fn SortBuiltins(
        ret: *mut vector_Builtin,
        this: *mut Self,
        profiling_file: *const i8,
        builtin_size: *const vector_u32,
    ) {
        Self::InitializeCallGraph(this, profiling_file, builtin_size);
        // Step 1: initialization.
        Self::InitializeClusters(this);
        // Step 2: Merge best predecessors.
        Self::MergeBestPredecessors(this);
        // Step 3: Sort clusters again.
        Self::SortClusters(this);
        let mut processed_builtins = unordered_set_Builtin::new();
        let _processed_builtins = rt::guard(&raw mut processed_builtins);
        *ret = vector_Builtin::new();
        let _builtin_order = rt::guard(ret);
        // For functions in the sorted cluster from step 3.
        let mut i: usize = 0;
        while i < vector_Cluster_ptr::size(&raw const (*this).clusters_) {
            let cls = *vector_Cluster_ptr::at(&raw mut (*this).clusters_, i);
            let mut j: usize = 0;
            while j < vector_Builtin::size(&raw const (*cls).targets_) {
                let builtin = *vector_Builtin::op_index(&raw mut (*cls).targets_, j);
                rt::check!(
                    AddBuiltinIfNotProcessed(builtin, ret, &raw mut processed_builtins),
                    V8_Fatal,
                    c"AddBuiltinIfNotProcessed(builtin, builtin_order, processed_builtins)"
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        // For the remaining builtins.
        let mut i: Builtin = Builtins::kFirst;
        while i <= Builtins::kLast {
            AddBuiltinIfNotProcessed(i, ret, &raw mut processed_builtins);
            op_inc(&raw mut i);
        }
        _builtin_order.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProbability {
    // There are a caller and a callee, we assume caller was invoked
    // "caller-count" times, it calls callee "call-count" times, the callee was
    // invoked "callee-count" times. imcoming_ means the possibity the callee
    // calls from caller, it was calculted by call-count / callee-count. If
    // callee-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    // to too small), we set imcoming_ as -1.
    pub incoming_: i32,
    // outgoing_ means the possibity the caller
    // calls to callee, it was calculted by call-count / caller-count. If
    // caller-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    // to too small), we set outgoing_ as -1. We didn't use outgoing_ as condition
    // for reordering builtins yet, but we could try to do some experiments with
    // it later for obtaining a better order of builtins.
    pub outgoing_: i32,
}

impl CallProbability {
    #[inline]
    pub unsafe fn new(incoming: i32, outgoing: i32) -> Self { Self { incoming_: incoming, outgoing_: outgoing } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter {
    pub kMinEdgeProbabilityThreshold: i32,
    pub kMaxClusterSize: u32,
    pub kMaxDensityDecreaseThreshold: u32,
    pub kBuiltinCallBlockDensityMarker: string,
    pub kBuiltinDensityMarker: string,
    pub clusters_: vector_Cluster_ptr,
    pub builtin_density_order_: vector_BuiltinDensitySlot,
    pub call_graph_: unordered_map_Builtin_CallProbabilities,
    pub builtin_density_map_: unordered_map_Builtin_u32,
    pub builtin_size_: vector_u32,
    pub builtin_cluster_map_: unordered_map_Builtin_Cluster_ptr,
}

impl rt::Destroy for BuiltinsSorter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinsSorter) { BuiltinsSorter::dtor(this) }
}

// Pair of denstity of builtin and builtin id.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsSorter_BuiltinDensitySlot {
    pub density_: u32,
    pub builtin_: Builtin,
}

impl BuiltinsSorter_BuiltinDensitySlot {
    #[inline]
    pub unsafe fn new(density: u32, builtin: Builtin) -> Self { Self { density_: density, builtin_: builtin } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cluster {
    // Max initialized density was normalized as 10000.
    pub density_: u32,
    // Size of the cluster in bytes.
    pub size_: u32,
    pub targets_: vector_Builtin,
    pub sorter_: *mut BuiltinsSorter,
}

impl Cluster {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Builtin::dtor(&raw mut (*this).targets_); }
}
