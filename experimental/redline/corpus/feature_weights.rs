// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/feature_weights.cc, experimental/redline/corpus/feature_weights.h

use crate::experimental::redline::base::file_util::ReadFileToString;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::make_unique_FeatureWeights_0;
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_const_FeatureWeights_ptr_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __wrap_iter_const_pair_u32_f64_ptr, __wrap_iter_const_pair_u32_u32_ptr,
};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::unique_ptr::unique_ptr_FeatureWeights;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair};
use crate::lib::__vector::vector::{
    vector_BigO, vector_JsonValue, vector_Region, vector_f32, vector_pair_u32_f64, vector_pair_u32_u32,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;

pub static active_weights: rt::Global<__Cr_atomic_d8969<*const FeatureWeights>> = rt::Global::zeroed();

impl FeatureWeights {
    /// The table that the rarity strategy uses (nullptr: all weights are 1).
    /// SetActive() must be called before the workers start, and the table must
    /// stay alive until they stop.
    pub unsafe fn Active() -> *const Self {
        __atomic_base_const_FeatureWeights_ptr_0::__Cr_load_memory_order_const_a0a8f(
            active_weights.p() as *const __atomic_base_const_FeatureWeights_ptr_0,
            memory_order_acquire,
        )
    }

    pub unsafe fn SetActive(weights: *const Self) {
        __atomic_base_const_FeatureWeights_ptr_0::store(
            active_weights.p() as *mut __atomic_base_const_FeatureWeights_ptr_0,
            weights,
            memory_order_release,
        );
    }

    /// `targets` maps edge indices to target weights (pairs of edge and weight).
    /// `focus` holds the focus edges (empty: no focus).
    pub unsafe fn Build(
        coverage: *const CoverageMap,
        params: *const FeatureWeights_Params,
        targets: *const vector_pair_u32_f64,
        focus: *const vector_pair_u32_u32,
    ) -> unique_ptr_FeatureWeights {
        let mut result = make_unique_FeatureWeights_0();
        let _result = rt::guard(&raw mut result);
        let features = CoverageMap::num_edges(coverage);
        let edges = CoverageMap::real_edges(coverage);
        rt::local!(region, vector_f32);
        vector_f32::__Cr_ctor_usize_T_653eb(region, (edges as usize).wrapping_add(1), &1.0);
        let _region = rt::guard(region);
        // Whether each edge is an optimized code feature.
        let kOptimizedRegion = true;
        rt::local!(region_kind, vector_bool);
        vector_bool::ctor_bool_ref(region_kind, (edges as usize).wrapping_add(1), &false);
        let _region_kind = rt::guard(region_kind);
        // With a focus: whether each edge is in the focus.
        let mut edge_focus = vector_bool::new();
        let _edge_focus = rt::guard(&raw mut edge_focus);
        if !vector_pair_u32_u32::empty(focus) {
            vector_bool::assign(&raw mut edge_focus, (edges as usize).wrapping_add(1), &false);
        }
        let range_1 = CoverageMap::regions(coverage);
        for r in rt::each(vector_Region::begin_const(range_1).__i_, vector_Region::end_const(range_1).__i_) {
            let mut w: f64 = 1.0;
            if (*r).kind == region_kind::kBuiltins {
                w = (*params).builtins;
            } else if (*r).kind == region_kind::kOptimized {
                w = (*params).optimized;
            }
            let mut i: u32 = 0;
            while i < (*r).count {
                *vector_f32::op_index(region, (*r).first.wrapping_add(i) as usize) = w as f32;
                if (*r).kind == region_kind::kOptimized {
                    __bit_reference::<vector_bool>::op_assign(
                        &mut vector_bool::op_index(region_kind, (*r).first.wrapping_add(i) as usize),
                        kOptimizedRegion,
                    );
                }
                if !vector_bool::empty(&raw const edge_focus)
                    && (*params).optimized_in_focus
                    && (*r).kind == region_kind::kOptimized
                {
                    __bit_reference::<vector_bool>::op_assign(
                        &mut vector_bool::op_index(&raw mut edge_focus, (*r).first.wrapping_add(i) as usize),
                        true,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        let mut begin_2 = vector_pair_u32_u32::begin_const(focus);
        let end_2 = vector_pair_u32_u32::end_const(focus);
        while !__Cr_op_eq_T_T_1f82b::<pair<u32, u32>>(begin_2, end_2) {
            let parts = begin_2.op_deref();
            let first = __Cr_get_T_604_b0417::<u32, u32>(parts);
            let last = __Cr_get_T_604_94f2d::<u32, u32>(parts);
            let mut edge = (*first).max(1);
            while edge <= (*last).min(edges) {
                if !vector_bool::op_index(&raw mut edge_focus, edge as usize).to_bool() {
                    let p_1 = &raw mut (*result.op_arrow()).focus_edges_;
                    *p_1 = (*p_1).wrapping_add(1);
                }
                __bit_reference::<vector_bool>::op_assign(
                    &mut vector_bool::op_index(&raw mut edge_focus, edge as usize),
                    true,
                );
                edge = edge.wrapping_add(1);
            }
            __wrap_iter_const_pair_u32_u32_ptr::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        if (*result.op_arrow()).focus_edges_ != 0 {
            vector_pair_u32_u32::__Cr_op_assign_T_07a5f(&raw mut (*result.op_arrow()).focus_, focus);
        } else {
            vector_bool::clear(&raw mut edge_focus);
        }
        rt::local!(target, vector_f32);
        vector_f32::__Cr_ctor_usize_T_653eb(target, (edges as usize).wrapping_add(1), &0.0);
        let _target = rt::guard(target);
        let mut begin_3 = vector_pair_u32_f64::begin_const(targets);
        let end_3 = vector_pair_u32_f64::end_const(targets);
        while !__Cr_op_eq_T_T_1f82b::<pair<u32, f64>>(begin_3, end_3) {
            'next: {
                let parts_2 = begin_3.op_deref();
                let mut edge = __Cr_get_T_604_b0417::<u32, f64>(parts_2);
                let weight = __Cr_get_T_604_94f2d::<u32, f64>(parts_2);
                if *edge == 0 || *edge > edges {
                    break 'next;
                }
                *vector_f32::op_index(target, *edge as usize) =
                    rt::max(*vector_f32::op_index(target, *edge as usize), *weight as f32);
                if !vector_bool::empty(&raw const edge_focus) {
                    __bit_reference::<vector_bool>::op_assign(
                        &mut vector_bool::op_index(&raw mut edge_focus, *edge as usize),
                        true,
                    );
                }
            }
            __wrap_iter_const_pair_u32_f64_ptr::__Cr_op_inc_9f5ff(&raw mut begin_3);
        }
        let mut edge: u32 = 1;
        while edge <= edges {
            if *vector_f32::op_index(target, edge as usize) > 0.0 {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut (*result.op_arrow()).target_edges_, edge);
            }
            if *vector_f32::op_index(target, edge as usize) >= 1.0 {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut (*result.op_arrow()).line_target_edges_, edge);
            }
            edge = edge.wrapping_add(1);
        }
        vector_f32::assign_usize_T(&raw mut (*result.op_arrow()).weights_, (features as usize).wrapping_add(1), &1.0);
        vector_bool::assign(&raw mut (*result.op_arrow()).is_target_, (features as usize).wrapping_add(1), &false);
        if !vector_bool::empty(&raw const edge_focus) {
            vector_bool::assign(&raw mut (*result.op_arrow()).in_focus_, (features as usize).wrapping_add(1), &false);
        } else if !(*params).optimized_in_focus {
            vector_bool::assign(&raw mut (*result.op_arrow()).in_focus_, (features as usize).wrapping_add(1), &true);
        }
        let mut f: u32 = 1;
        while f <= features {
            'next: {
                let mut edge = CoverageMap::EdgeOf(coverage, f);
                if edge == 0 {
                    break 'next;
                }
                // Only the code edge of a target is a target feature. Its hit count
                // buckets keep the boosted weight, but they change with most edits of a
                // program, and only large programs reach the high buckets.
                __bit_reference::<vector_bool>::op_assign(
                    &mut vector_bool::op_index(&raw mut (*result.op_arrow()).is_target_, f as usize),
                    f <= edges && *vector_f32::op_index(target, edge as usize) > 0.0,
                );
                let mut w = *vector_f32::op_index(region, edge as usize) as f64
                    * (1.0 + (*params).target_boost * *vector_f32::op_index(target, edge as usize) as f64);
                if f > edges {
                    let bucket = f.wrapping_sub(CoverageMap::bucket_base(coverage)) % CoverageMap::kBuckets;
                    w *= if bucket == 0 { 0.0 } else { (*params).bucket };
                }
                if !vector_bool::empty(&raw const edge_focus) {
                    __bit_reference::<vector_bool>::op_assign___bit_reference_vector_bool_1_ref(
                        &mut vector_bool::op_index(&raw mut (*result.op_arrow()).in_focus_, f as usize),
                        vector_bool::op_index(&raw mut edge_focus, edge as usize),
                    );
                    // Optimized code features outside the focus keep their weight.
                    if !vector_bool::op_index(&raw mut edge_focus, edge as usize).to_bool()
                        && vector_bool::op_index(region_kind, edge as usize).to_bool() != kOptimizedRegion
                    {
                        w *= (*params).unfocused;
                        // Without drop_unfocused, a code edge outside the focus still admits
                        // a program, with its lower weight.
                        if !(*params).drop_unfocused {
                            __bit_reference::<vector_bool>::op_assign(
                                &mut vector_bool::op_index(&raw mut (*result.op_arrow()).in_focus_, f as usize),
                                true,
                            );
                        }
                    }
                } else if !(*params).optimized_in_focus
                    && vector_bool::op_index(region_kind, edge as usize).to_bool() == kOptimizedRegion
                    && !vector_bool::op_index(&raw mut (*result.op_arrow()).is_target_, f as usize).to_bool()
                {
                    __bit_reference::<vector_bool>::op_assign(
                        &mut vector_bool::op_index(&raw mut (*result.op_arrow()).in_focus_, f as usize),
                        false,
                    );
                }
                *vector_f32::op_index(&raw mut (*result.op_arrow()).weights_, f as usize) = w as f32;
                if w != 1.0 {
                    (*result.op_arrow()).non_trivial_ = true;
                }
            }
            f = f.wrapping_add(1);
        }
        core::mem::forget(_result);
        result
    }
}

/// Reads a targets file written by tools/change_targets.py. Returns the pairs of
/// edge and weight, and the focus ranges (empty if the file has no focus).
/// Also returns the number of code edges of the d8 that the file was made for
/// (0 if the file does not say).
pub unsafe fn ReadTargetsFile(
    path: *const basic_string<i8>,
    targets: *mut vector_pair_u32_f64,
    focus: *mut vector_pair_u32_u32,
    code_edges: *mut u32,
    error: *mut basic_string<i8>,
) -> bool {
    rt::local!(text, basic_string<i8>);
    <basic_string<i8>>::ctor(text);
    let _text = rt::guard(text);
    if !ReadFileToString(path, text, error) {
        return false;
    }
    rt::local!(json, JsonValue);
    JsonValue::ctor(json);
    let _json = rt::guard(json);
    if !JsonValue::Parse(<basic_string<i8>>::to_string_view(text), json, error) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_2.p(), path, c": ".as_ptr());
                    t_2.live()
                },
                error,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    if JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"version".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        0,
    ) != 1
        || !JsonValue::is_array(JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"targets".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ))
    {
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_3.p(),
                path,
                c": not a targets file (version 1) of tools/change_targets.py".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    let file_edges = JsonValue::GetInt(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"code_edges".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        0,
    );
    *code_edges = if file_edges > 0 && file_edges <= 4294967295 { file_edges as u32 } else { 0 };
    let range_1 = JsonValue::as_array(JsonValue::Get(
        json,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"targets".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ));
    for entry in rt::each(vector_JsonValue::begin_const(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
        let edge = JsonValue::GetInt(
            entry,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"edge".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            0,
        );
        let weight = JsonValue::GetNumber(
            entry,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"w".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            1.0,
        );
        if edge <= 0 || edge > 4294967295 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_5.p(),
                            path,
                            c": invalid target entry ".as_ptr(),
                        );
                        t_5.live()
                    },
                    {
                        JsonValue::ToString(t_6.p(), entry);
                        t_6.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
            }
            return false;
        }
        vector_pair_u32_f64::__Cr_emplace_back_T_T_1091_e37cb(targets, edge as u32, weight);
    }
    let ranges = JsonValue::Get(
        JsonValue::Get(
            json,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"focus".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ranges".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    if JsonValue::is_array(ranges) {
        let range_2 = JsonValue::as_array(ranges);
        for range in rt::each(vector_JsonValue::begin_const(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
            if !JsonValue::is_array(range) || vector_JsonValue::size(JsonValue::as_array(range)) != 2 {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_7.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_8.p(),
                                path,
                                c": invalid focus range ".as_ptr(),
                            );
                            t_8.live()
                        },
                        {
                            JsonValue::ToString(t_9.p(), range);
                            t_9.live()
                        },
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_7.live());
                }
                return false;
            }
            let first = JsonValue::as_int(vector_JsonValue::op_index_const(JsonValue::as_array(range), 0));
            let last = JsonValue::as_int(vector_JsonValue::op_index_const(JsonValue::as_array(range), 1));
            if first <= 0 || last < first || last > 4294967295 {
                {
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_10.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_11.p(),
                                path,
                                c": invalid focus range ".as_ptr(),
                            );
                            t_11.live()
                        },
                        {
                            JsonValue::ToString(t_12.p(), range);
                            t_12.live()
                        },
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_10.live());
                }
                return false;
            }
            vector_pair_u32_u32::__Cr_emplace_back_T_T_1091_e37cb(focus, first as u32, last as u32);
        }
    }
    true
}

/// The weight of each coverage feature for the rarity strategy
/// (corpus/corpus.cc). A feature is an edge or a hit count bucket of a watched
/// edge (exec/coverage.h). The weight is
///
///   w(f) = region_weight(f) * (1 + target_boost * target(e)) * bucket_factor(f)
///          * focus_factor(f)
///
/// where e is the edge of f. target(e) is the target weight of e: 1.0 for a
/// changed line, 0.3 for a changed function, 0 for other edges (see
/// tools/change_targets.py). bucket_factor(f) is `bucket` for a bucket feature
/// and 1 for an edge. Bucket 0 (the edge ran once) repeats the edge bit, so
/// its weight is 0.
///
/// The focus is a set of code edges (for example, all edges of src/maglev/).
/// With a focus, the focused features are the focus edges, the target edges and
/// their buckets. Optimized code features are also focused when
/// optimized_in_focus is true. Without a focus, all non-optimized and target
/// features pass InFocus(). Optimized code features then pass InFocus() only
/// when optimized_in_focus is true. focus_factor(f) is 1 for a feature in the
/// focus and `unfocused` for non-optimized features outside a code-edge focus.
/// The fuzzer keeps a new program only if it has a new feature in the focus
/// (Fuzzer::KeepFocused).
///
/// The fuzzer builds the table once, after the targets start, and publishes it
/// with SetActive(). The rarity strategy reads it with Active(). Without a
/// table, all weights are 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureWeights {
    pub weights_: vector_f32,
    pub is_target_: vector_bool,
    pub in_focus_: vector_bool,
    pub focus_: vector_pair_u32_u32,
    pub focus_edges_: u32,
    pub target_edges_: vector_BigO,
    pub line_target_edges_: vector_BigO,
    pub non_trivial_: bool,
}

impl FeatureWeights {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).weights_ = vector_f32::new();
        (*this).is_target_ = vector_bool::new();
        (*this).in_focus_ = vector_bool::new();
        (*this).focus_ = vector_pair_u32_u32::new();
        (*this).focus_edges_ = 0;
        (*this).target_edges_ = vector_BigO::new();
        (*this).line_target_edges_ = vector_BigO::new();
        (*this).non_trivial_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).line_target_edges_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).target_edges_);
        vector_pair_u32_u32::__Cr_dtor_6810b(&raw mut (*this).focus_);
        vector_bool::dtor(&raw mut (*this).in_focus_);
        vector_bool::dtor(&raw mut (*this).is_target_);
        vector_f32::__Cr_dtor_6810b(&raw mut (*this).weights_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureWeights_Params {
    pub builtins: f64,
    pub optimized: f64,
    pub bucket: f64,
    pub target_boost: f64,
    pub unfocused: f64,
    /// Whether optimized code features pass Fuzzer::KeepFocused. When false,
    /// they only weigh in the rarity strategy, and a new program needs a new
    /// non-optimized or target feature.
    pub optimized_in_focus: bool,
    /// With a focus: whether Fuzzer::KeepFocused drops a new program whose new
    /// code edges are all outside the focus. When false, such a program enters
    /// the corpus, and the focus only lowers the weight of its edges
    /// (`unfocused`).
    pub drop_unfocused: bool,
}

impl FeatureWeights_Params {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            builtins: 0.5,
            optimized: 5.0,
            bucket: 0.5,
            target_boost: 20.0,
            unfocused: 0.1,
            optimized_in_focus: false,
            drop_unfocused: true,
        }
    }
}

impl FeatureWeights {
    /// Weight of feature `index` (1.0 outside the table).
    #[inline]
    pub unsafe fn Of(this: *const Self, index: u32) -> f64 {
        if (index as usize) < vector_f32::size(&raw const (*this).weights_) {
            *vector_f32::op_index_const(&raw const (*this).weights_, index as usize) as f64
        } else {
            1.0
        }
    }

    /// True if feature `index` is a target edge or a bucket of a target edge.
    #[inline]
    pub unsafe fn IsTarget(this: *const Self, index: u32) -> bool {
        (index as usize) < vector_bool::size(&raw const (*this).is_target_)
            && vector_bool::op_index_const(&raw const (*this).is_target_, index as usize)
    }

    /// True if there is a code-edge focus.
    #[inline]
    pub unsafe fn has_focus(this: *const Self) -> bool { !vector_pair_u32_u32::empty(&raw const (*this).focus_) }

    /// True if InFocus filters corpus admission (a focus is active or
    /// optimized_in_focus is false).
    #[inline]
    pub unsafe fn filters_admission(this: *const Self) -> bool { !vector_bool::empty(&raw const (*this).in_focus_) }

    /// True if feature `index` passes corpus admission.
    #[inline]
    pub unsafe fn InFocus(this: *const Self, index: u32) -> bool {
        vector_bool::empty(&raw const (*this).in_focus_)
            || ((index as usize) < vector_bool::size(&raw const (*this).in_focus_)
                && vector_bool::op_index_const(&raw const (*this).in_focus_, index as usize))
    }

    /// The focus edges (for the statistics).
    #[inline]
    pub unsafe fn focus(this: *const Self) -> *const vector_pair_u32_u32 { &raw const (*this).focus_ }

    #[inline]
    pub unsafe fn focus_edges(this: *const Self) -> u32 { (*this).focus_edges_ }

    /// The target edges, sorted (for the statistics), and the subset on changed
    /// lines (target weight 1 or more).
    #[inline]
    pub unsafe fn target_edges(this: *const Self) -> *const vector_BigO { &raw const (*this).target_edges_ }

    #[inline]
    pub unsafe fn line_target_edges(this: *const Self) -> *const vector_BigO { &raw const (*this).line_target_edges_ }
}
