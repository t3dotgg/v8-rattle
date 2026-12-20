// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/sort-builtins.cc, src/snapshot/sort-builtins.h

use crate::builtin_definitions::builtin;
use crate::imports::{__errno_location, strtol, strtoul};
use crate::include::v8_internal::MB;
use crate::lib::__algorithm::sort::{sort_0423, sort_e1ea};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_eaaf};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_i32_50d3};
use crate::lib::__vector::vector::{vector_BigO, vector_BuiltinDensitySlot, vector_Cluster_ptr, vector_i32};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::set::set_i32;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::unordered_map::{
    CallProbabilities, __Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_Builtin_CallProbabilities,
    unordered_map_Builtin_Cluster_ptr, unordered_map_Builtin_u32, unordered_map_i32_set_Builtin,
    unordered_map_string_i32,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_i32_455_c5fa3};
use crate::src::builtins::builtins::{Builtin, Builtins, op_inc};
use crate::src::copies::lib::__algorithm::remove_if::remove_if_5508;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;

impl Cluster {
    pub unsafe fn ctor(this: *mut Self, density: u32, size: u32, target: Builtin, sorter: *mut BuiltinsSorter) {
        (*this).density_ = density;
        (*this).size_ = size;
        (*this).targets_ = vector_i32::new();
        (*this).sorter_ = sorter;
        rt::check!((*this).size_ != 0, V8_Fatal, c"size_");
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).targets_, target);
        *unordered_map_Builtin_Cluster_ptr::__Cr_op_index_Builtin_ref_b6aa1(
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
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).kBuiltinCallBlockDensityMarker,
            c"block_count".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).kBuiltinDensityMarker,
            c"builtin_count".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*this).clusters_ = vector_Cluster_ptr::new();
        (*this).builtin_density_order_ = vector_BuiltinDensitySlot::new();
        (*this).call_graph_ = unordered_map_Builtin_CallProbabilities::new();
        (*this).builtin_density_map_ = unordered_map_Builtin_u32::new();
        (*this).builtin_size_ = vector_BigO::new();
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
        unordered_map_Builtin_Cluster_ptr::__Cr_dtor_0fbf7(&raw mut (*this).builtin_cluster_map_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).builtin_size_);
        unordered_map_Builtin_u32::__Cr_dtor_0fbf7(&raw mut (*this).builtin_density_map_);
        unordered_map_Builtin_CallProbabilities::__Cr_dtor_fdb5f(&raw mut (*this).call_graph_);
        vector_BuiltinDensitySlot::__Cr_dtor_6810b(&raw mut (*this).builtin_density_order_);
        vector_Cluster_ptr::__Cr_dtor_6810b(&raw mut (*this).clusters_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kBuiltinDensityMarker);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kBuiltinCallBlockDensityMarker);
    }
}

impl Cluster {
    pub unsafe fn Merge(this: *mut Self, other: *mut Self) {
        for mut builtin in rt::values(
            vector_i32::begin(&raw mut (*other).targets_).__i_,
            vector_i32::end(&raw mut (*other).targets_).__i_,
        ) {
            vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).targets_, builtin);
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
        vector_i32::__Cr_clear_b473f(&raw mut (*other).targets_);
    }

    pub unsafe fn time_approximation(this: *mut Self) -> usize {
        ((*this).size_ as usize).wrapping_mul((*this).density_ as usize)
    }
}

impl BuiltinsSorter {
    pub unsafe fn InitializeClusters(this: *mut Self) {
        let mut i: u32 = 0;
        while i < vector_BigO::size(&raw const (*this).builtin_size_) as u32 {
            'next: {
                let id = Builtins::FromInt(i as i32);
                let kind = Builtins::KindOf(id);
                if kind == Builtins::ASM || kind == Builtins::CPP {
                    // CHECK there is no data for execution count for non TurboFan compiled
                    // builtin.
                    let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                        *unordered_map_Builtin_u32::__Cr_op_index_Builtin_ref_ce67b(
                            &raw mut (*this).builtin_density_map_,
                            &raw const id,
                        ),
                        0,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builtin_density_map_[id] == 0");
                    break 'next;
                }
                let cls = rt::operator_new(size_of::<Cluster>()) as *mut Cluster;
                Cluster::ctor(
                    cls,
                    *unordered_map_Builtin_u32::__Cr_op_index_Builtin_ref_ce67b(
                        &raw mut (*this).builtin_density_map_,
                        &raw const id,
                    ),
                    *vector_BigO::op_index(&raw mut (*this).builtin_size_, i as usize),
                    id,
                    this,
                );
                vector_Cluster_ptr::__Cr_push_back_T_7444b(&raw mut (*this).clusters_, cls);
                vector_BuiltinDensitySlot::__Cr_push_back_T_780bf(
                    &raw mut (*this).builtin_density_order_,
                    BuiltinsSorter_BuiltinDensitySlot::new(
                        *unordered_map_Builtin_u32::__Cr_op_index_Builtin_ref_ce67b(
                            &raw mut (*this).builtin_density_map_,
                            &raw const id,
                        ),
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
        let mut bestPred = builtin::NoBuiltinId;
        let mut bestProb: i32 = 0;
        let mut caller_it = unordered_map_Builtin_CallProbabilities::begin(&raw mut (*this).call_graph_);
        while !__Cr_op_eq_T_T_95895::<Builtin, CallProbabilities>(
            caller_it,
            unordered_map_Builtin_CallProbabilities::end(&raw mut (*this).call_graph_),
        ) {
            'next: {
                let caller = (*caller_it.op_arrow()).first;
                let callees_prob = &raw const (*caller_it.op_arrow()).second;
                if CallProbabilities::__Cr_count_Builtin_ref_const_d731b(callees_prob, &raw const callee) > 0 {
                    let incoming_prob =
                        (*CallProbabilities::at_Builtin_ref_const(callees_prob, &raw const callee)).incoming_;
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
                let predCls = *unordered_map_Builtin_Cluster_ptr::__Cr_op_index_Builtin_ref_b6aa1(
                    &raw mut (*this).builtin_cluster_map_,
                    &raw const bestPred,
                );
                let succCls = *unordered_map_Builtin_Cluster_ptr::__Cr_op_index_Builtin_ref_b6aa1(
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
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_eaaf>>::op_post_inc(&raw mut caller_it, 0);
        }
        bestPred
    }

    pub unsafe fn MergeBestPredecessors(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_BuiltinDensitySlot::size(&raw const (*this).builtin_density_order_) {
            let id = (*vector_BuiltinDensitySlot::op_index(&raw mut (*this).builtin_density_order_, i)).builtin_;
            let succ_cluster = *unordered_map_Builtin_Cluster_ptr::__Cr_op_index_Builtin_ref_b6aa1(
                &raw mut (*this).builtin_cluster_map_,
                &raw const id,
            );
            let bestPred = Self::FindBestPredecessorOf(this, id);
            if bestPred != builtin::NoBuiltinId {
                let pred_cluster = *unordered_map_Builtin_Cluster_ptr::__Cr_op_index_Builtin_ref_b6aa1(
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
        vector_Cluster_ptr::__Cr_erase_T_T_dadc1(
            &raw mut (*this).clusters_,
            __wrap_iter::<*const *mut Cluster>::new_T_56(remove_if_5508(
                vector_Cluster_ptr::begin(&raw mut (*this).clusters_),
                vector_Cluster_ptr::end(&raw mut (*this).clusters_),
                BuiltinsSorter_SortClusters_Lambda_150 { _empty: 0 },
            )),
            __wrap_iter::<*const *mut Cluster>::new_T_56(vector_Cluster_ptr::end(&raw mut (*this).clusters_)),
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
    pub unsafe fn call(this: *const Self, x: *const Cluster) -> bool { vector_i32::empty(&raw const (*x).targets_) }
}

pub unsafe fn AddBuiltinIfNotProcessed(
    mut builtin: Builtin,
    order: *mut vector_i32,
    processed_builtins: *mut unordered_set_i32,
) -> bool {
    if unordered_set_i32::count_Builtin_ref(processed_builtins, &raw const builtin) == 0 {
        vector_i32::__Cr_push_back_T_7444b(order, builtin);
        unordered_set_i32::emplace_Builtin_ref(processed_builtins, &raw mut builtin);
        return true;
    }
    false
}

impl BuiltinsSorter {
    pub unsafe fn ProcessBlockCountLineInfo(
        this: *mut Self,
        line_stream: *mut istringstream,
        name2id: *mut unordered_map_string_i32,
    ) {
        // Any line starting with kBuiltinCallBlockDensityMarker is a normalized
        // execution count of block with call. The format is:
        //   literal kBuiltinCallBlockDensityMarker , caller , block ,
        //   normalized_count
        rt::local!(token, basic_string<i8>);
        <basic_string<i8>>::ctor(token);
        let _token = rt::guard(token);
        rt::local!(caller_name, basic_string<i8>);
        <basic_string<i8>>::ctor(caller_name);
        let _caller_name = rt::guard(caller_name);
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, caller_name, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, caller_name, ',')"
        );
        let mut caller_id = *unordered_map_string_i32::__Cr_op_index_string_ref_38967(name2id, caller_name);
        let profiler = BuiltinsCallGraph::Get();
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let block_id = strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
            V8_Fatal,
            c"errno == 0 && end != token.c_str()"
        );
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, token, ',')"
        );
        let normalized_count = strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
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
                unordered_map_Builtin_u32::__Cr_count_Builtin_ref_const_d731b(
                    &raw const (*this).builtin_density_map_,
                    &raw const caller_id
                ) != 0,
                V8_Fatal,
                c"builtin_density_map_.count(caller_id)"
            );
            let caller_density = *unordered_map_Builtin_u32::__Cr_at_Builtin_ref_d059b(
                &raw mut (*this).builtin_density_map_,
                &raw const caller_id,
            ) as i32;
            // TODO(v8:13938): Remove the below if check when we just store
            // interesting blocks (contain call other builtins) execution count into
            // profiling file.
            if unordered_map_i32_set_Builtin::count(block_callees, &raw const block_id) != 0 {
                // If the line of block density make sense (means it contain call to
                // other builtins in this block).
                let range_1 = unordered_map_i32_set_Builtin::at_const(block_callees, &raw const block_id);
                let mut begin_1 = set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(range_1);
                let end_1 = set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(range_1);
                while __Cr_op_ne_T_T_76893::<Builtin, __Cr___tree_node_51565<i32>>(begin_1, end_1) {
                    let callee_id = __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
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
                    if unordered_map_Builtin_u32::__Cr_count_Builtin_ref_const_d731b(
                        &raw const (*this).builtin_density_map_,
                        callee_id,
                    ) != 0
                    {
                        callee_density = *unordered_map_Builtin_u32::__Cr_at_Builtin_ref_d059b(
                            &raw mut (*this).builtin_density_map_,
                            callee_id,
                        ) as i32;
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
                    if unordered_map_Builtin_CallProbabilities::__Cr_count_Builtin_ref_const_80583(
                        &raw const (*this).call_graph_,
                        &raw const caller_id,
                    ) == 0
                    {
                        unordered_map_Builtin_CallProbabilities::emplace_Builtin_ref(
                            &raw mut (*this).call_graph_,
                            &raw mut caller_id,
                            &mut rt::scoped(CallProbabilities::new()).0,
                        );
                    }
                    let call_probs = unordered_map_Builtin_CallProbabilities::__Cr_at_Builtin_ref_ad42f(
                        &raw mut (*this).call_graph_,
                        &raw const caller_id,
                    );
                    CallProbabilities::emplace_Builtin_ref_CallProbability_ref(call_probs, callee_id, &raw mut probs);
                    __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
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
        name2id: *mut unordered_map_string_i32,
    ) {
        // Any line starting with kBuiltinDensityMarker is normalized execution count
        // for block 0 of a builtin, we take it as density of this builtin. The format
        // is:
        //   literal kBuiltinDensityMarker , builtin_name , density
        rt::local!(token, basic_string<i8>);
        <basic_string<i8>>::ctor(token);
        let _token = rt::guard(token);
        rt::local!(builtin_name, basic_string<i8>);
        <basic_string<i8>>::ctor(builtin_name);
        let _builtin_name = rt::guard(builtin_name);
        rt::check!(
            !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, builtin_name, b',' as i8),
                -3
            )),
            V8_Fatal,
            c"std::getline(line_stream, builtin_name, ',')"
        );
        getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8);
        rt::check!(
            ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
            V8_Fatal,
            c"line_stream.eof()"
        );
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        *__errno_location() = 0;
        let mut density = strtol(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as i32;
        rt::check!(
            *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
            V8_Fatal,
            c"errno == 0 && end != token.c_str()"
        );
        let mut builtin_id = *unordered_map_string_i32::__Cr_op_index_string_ref_38967(name2id, builtin_name);
        unordered_map_Builtin_u32::emplace_Builtin_ref_i32_ref(
            &raw mut (*this).builtin_density_map_,
            &raw mut builtin_id,
            &raw mut density,
        );
    }

    pub unsafe fn InitializeCallGraph(this: *mut Self, profiling_file: *const i8, size: *const vector_BigO) {
        rt::local!(file, ifstream);
        ifstream::ctor(file, profiling_file, ios_base::in_);
        let _file = rt::guard(file);
        rt::check!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), V8_Fatal, c"Can't read log file");
        let mut name2id = unordered_map_string_i32::new();
        let _name2id = rt::guard(&raw mut name2id);
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            {
                rt::local!(name, basic_string<i8>);
                <basic_string<i8>>::ctor_0(name, Builtins::name(i), rt::zeroed!(allocator<i8>));
                let _name = rt::guard(name);
                unordered_map_string_i32::emplace_string_ref_Builtin_ref(&raw mut name2id, name, &raw mut i);
                vector_BigO::__Cr_push_back_T_7444b(
                    &raw mut (*this).builtin_size_,
                    *vector_BigO::__Cr_at_usize_const_2bde3(size, i as u32 as usize),
                );
            }
            op_inc(&raw mut i);
        }
        {
            rt::local!(line, basic_string<i8>);
            <basic_string<i8>>::ctor(line);
            let _line = rt::guard(line);
            while ios::to_bool(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8(file as *mut istream, line),
                -3,
            )) {
                rt::local!(token, basic_string<i8>);
                <basic_string<i8>>::ctor(token);
                let _token = rt::guard(token);
                rt::local!(line_stream, istringstream);
                istringstream::__Cr_ctor_string_ref_u32_1dc80(line_stream, line, ios_base::in_);
                let _line_stream = rt::guard(line_stream);
                // We must put lines start with kBuiltinDensityMarker before lines start
                // with kBuiltinCallBlockDensityMarker, because we have to density to
                // calculate call prob.
                if ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                    getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                    -3,
                )) {
                    continue;
                }
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    token,
                    &raw const (*this).kBuiltinCallBlockDensityMarker,
                ) {
                    Self::ProcessBlockCountLineInfo(this, line_stream, &raw mut name2id);
                } else if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    token,
                    &raw const (*this).kBuiltinDensityMarker,
                ) {
                    Self::ProcessBuiltinDensityLineInfo(this, line_stream, &raw mut name2id);
                }
            }
        }
    }

    pub unsafe fn SortBuiltins(
        ret: *mut vector_i32,
        this: *mut Self,
        profiling_file: *const i8,
        builtin_size: *const vector_BigO,
    ) {
        Self::InitializeCallGraph(this, profiling_file, builtin_size);
        // Step 1: initialization.
        Self::InitializeClusters(this);
        // Step 2: Merge best predecessors.
        Self::MergeBestPredecessors(this);
        // Step 3: Sort clusters again.
        Self::SortClusters(this);
        let mut processed_builtins = unordered_set_i32::new();
        let _processed_builtins = rt::guard(&raw mut processed_builtins);
        *ret = vector_i32::new();
        let _builtin_order = rt::guard(ret);
        // For functions in the sorted cluster from step 3.
        let mut i: usize = 0;
        while i < vector_Cluster_ptr::size(&raw const (*this).clusters_) {
            let cls = *vector_Cluster_ptr::__Cr_at_usize_ca7ed(&raw mut (*this).clusters_, i);
            let mut j: usize = 0;
            while j < vector_i32::size(&raw const (*cls).targets_) {
                let builtin = *vector_i32::op_index(&raw mut (*cls).targets_, j);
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
        let mut i = Builtins::kFirst;
        while i <= Builtins::kLast {
            AddBuiltinIfNotProcessed(i, ret, &raw mut processed_builtins);
            op_inc(&raw mut i);
        }
        core::mem::forget(_builtin_order);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProbability {
    /// There are a caller and a callee, we assume caller was invoked
    /// "caller-count" times, it calls callee "call-count" times, the callee was
    /// invoked "callee-count" times. imcoming_ means the possibity the callee
    /// calls from caller, it was calculted by call-count / callee-count. If
    /// callee-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    /// to too small), we set imcoming_ as -1.
    pub incoming_: i32,
    /// outgoing_ means the possibity the caller
    /// calls to callee, it was calculted by call-count / caller-count. If
    /// caller-count is 0 (may not be compiled by TurboFan or normalized as 0 due
    /// to too small), we set outgoing_ as -1. We didn't use outgoing_ as condition
    /// for reordering builtins yet, but we could try to do some experiments with
    /// it later for obtaining a better order of builtins.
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
    pub kBuiltinCallBlockDensityMarker: basic_string<i8>,
    pub kBuiltinDensityMarker: basic_string<i8>,
    pub clusters_: vector_Cluster_ptr,
    pub builtin_density_order_: vector_BuiltinDensitySlot,
    pub call_graph_: unordered_map_Builtin_CallProbabilities,
    pub builtin_density_map_: unordered_map_Builtin_u32,
    pub builtin_size_: vector_BigO,
    pub builtin_cluster_map_: unordered_map_Builtin_Cluster_ptr,
}

impl rt::Destroy for BuiltinsSorter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinsSorter) { BuiltinsSorter::dtor(this) }
}

/// Pair of denstity of builtin and builtin id.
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
    /// Max initialized density was normalized as 10000.
    pub density_: u32,
    /// Size of the cluster in bytes.
    pub size_: u32,
    pub targets_: vector_i32,
    pub sorter_: *mut BuiltinsSorter,
}

impl Cluster {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::__Cr_dtor_6810b(&raw mut (*this).targets_); }
}
