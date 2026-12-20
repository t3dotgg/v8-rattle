// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/feature_weights.cc, experimental/redline/corpus/feature_weights.h

use crate::experimental::redline::base::file_util::ReadFileToString;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__atomic::atomic::{
    __atomic_base_const_FeatureWeights_ptr_0, atomic_const_FeatureWeights_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_u32_f64_ptr, op_eq___wrap_iter_const_pair_u32_f64_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_FeatureWeights_0, unique_ptr_FeatureWeights,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    get_0_u32_f64, get_0_u32_u32, get_1_u32_f64, get_1_u32_u32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_JsonValue, vector_Region, vector_pair_u32_f64};
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_u32_u32_ptr, op_eq___wrap_iter_const_pair_u32_u32_ptr_ref,
};
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_pair_u32_u32, vector_u32};

pub static active_weights: rt::Global<atomic_const_FeatureWeights_ptr> = rt::Global::zeroed();

impl FeatureWeights {
    // static
    pub unsafe fn Active() -> *const Self {
        __atomic_base_const_FeatureWeights_ptr_0::load(
            active_weights.p() as *const __atomic_base_const_FeatureWeights_ptr_0,
            memory_order_acquire,
        )
    }

    // static
    pub unsafe fn SetActive(weights: *const Self) {
        __atomic_base_const_FeatureWeights_ptr_0::store(
            active_weights.p() as *mut __atomic_base_const_FeatureWeights_ptr_0,
            weights,
            memory_order_release,
        );
    }

    // static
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
        let mut region = rt::room!(vector_f32);
        vector_f32::ctor_usize(&raw mut region, (edges as usize).wrapping_add(1), &1.0);
        let _region = rt::guard(&raw mut region);
        // Whether each edge is an optimized code feature.
        let kOptimizedRegion: bool = true;
        let mut region_kind = rt::room!(vector_bool);
        vector_bool::ctor_bool_ref(&raw mut region_kind, (edges as usize).wrapping_add(1), &false);
        let _region_kind = rt::guard(&raw mut region_kind);
        // With a focus: whether each edge is in the focus.
        let mut edge_focus = vector_bool::new();
        let _edge_focus = rt::guard(&raw mut edge_focus);
        if !vector_pair_u32_u32::empty(focus) {
            vector_bool::assign(&raw mut edge_focus, (edges as usize).wrapping_add(1), &false);
        }
        let range_1: *const vector_Region = CoverageMap::regions(coverage);
        for r in rt::each(vector_Region::begin_const(range_1).__i_, vector_Region::end_const(range_1).__i_) {
            let mut w: f64 = 1.0;
            if (*r).kind == region_kind::kBuiltins {
                w = (*params).builtins;
            } else if (*r).kind == region_kind::kOptimized {
                w = (*params).optimized;
            }
            let mut i: u32 = 0;
            while i < (*r).count {
                *vector_f32::op_index(&raw mut region, (*r).first.wrapping_add(i) as usize) = w as f32;
                if (*r).kind == region_kind::kOptimized {
                    __bit_reference_vector_bool_1::op_assign(
                        &mut vector_bool::op_index(&raw mut region_kind, (*r).first.wrapping_add(i) as usize),
                        kOptimizedRegion,
                    );
                }
                if !vector_bool::empty(&raw const edge_focus)
                    && (*params).optimized_in_focus
                    && (*r).kind == region_kind::kOptimized
                {
                    __bit_reference_vector_bool_1::op_assign(
                        &mut vector_bool::op_index(&raw mut edge_focus, (*r).first.wrapping_add(i) as usize),
                        true,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        let mut begin_2 = vector_pair_u32_u32::begin_const(focus);
        let end_2 = vector_pair_u32_u32::end_const(focus);
        while !op_eq___wrap_iter_const_pair_u32_u32_ptr_ref(begin_2, end_2) {
            let parts: *const pair_u32_u32 = begin_2.op_deref();
            let first: *const u32 = get_0_u32_u32(parts);
            let last: *const u32 = get_1_u32_u32(parts);
            let mut edge: u32 = (*first).max(1);
            while edge <= (*last).min(edges) {
                if !vector_bool::op_index(&raw mut edge_focus, edge as usize).to_bool() {
                    let p_1 = &raw mut (*result.op_arrow()).focus_edges_;
                    *p_1 = (*p_1).wrapping_add(1);
                }
                __bit_reference_vector_bool_1::op_assign(
                    &mut vector_bool::op_index(&raw mut edge_focus, edge as usize),
                    true,
                );
                edge = edge.wrapping_add(1);
            }
            __wrap_iter_const_pair_u32_u32_ptr::op_inc(&raw mut begin_2);
        }
        if (*result.op_arrow()).focus_edges_ != 0 {
            vector_pair_u32_u32::__Cr_op_assign_vector_pair_u32_u32_ref_6c398(
                &raw mut (*result.op_arrow()).focus_,
                focus,
            );
        } else {
            vector_bool::clear(&raw mut edge_focus);
        }
        let mut target = rt::room!(vector_f32);
        vector_f32::ctor_usize(&raw mut target, (edges as usize).wrapping_add(1), &0.0);
        let _target = rt::guard(&raw mut target);
        let mut begin_3 = vector_pair_u32_f64::begin_const(targets);
        let end_3 = vector_pair_u32_f64::end_const(targets);
        while !op_eq___wrap_iter_const_pair_u32_f64_ptr_ref(begin_3, end_3) {
            'next: {
                let parts_2: *const pair_u32_f64 = begin_3.op_deref();
                let mut edge: *const u32 = get_0_u32_f64(parts_2);
                let weight: *const f64 = get_1_u32_f64(parts_2);
                if *edge == 0 || *edge > edges {
                    break 'next;
                }
                *vector_f32::op_index(&raw mut target, *edge as usize) =
                    rt::max(*vector_f32::op_index(&raw mut target, *edge as usize), *weight as f32);
                if !vector_bool::empty(&raw const edge_focus) {
                    __bit_reference_vector_bool_1::op_assign(
                        &mut vector_bool::op_index(&raw mut edge_focus, *edge as usize),
                        true,
                    );
                }
            }
            __wrap_iter_const_pair_u32_f64_ptr::op_inc(&raw mut begin_3);
        }
        let mut edge: u32 = 1;
        while edge <= edges {
            if *vector_f32::op_index(&raw mut target, edge as usize) > 0.0 {
                vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut (*result.op_arrow()).target_edges_, &raw const edge);
            }
            if *vector_f32::op_index(&raw mut target, edge as usize) >= 1.0 {
                vector_u32::__Cr_push_back_u32_ref_333f9(
                    &raw mut (*result.op_arrow()).line_target_edges_,
                    &raw const edge,
                );
            }
            edge = edge.wrapping_add(1);
        }
        vector_f32::assign(&raw mut (*result.op_arrow()).weights_, (features as usize).wrapping_add(1), &1.0);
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
                __bit_reference_vector_bool_1::op_assign(
                    &mut vector_bool::op_index(&raw mut (*result.op_arrow()).is_target_, f as usize),
                    f <= edges && *vector_f32::op_index(&raw mut target, edge as usize) > 0.0,
                );
                let mut w: f64 = *vector_f32::op_index(&raw mut region, edge as usize) as f64
                    * (1.0 + (*params).target_boost * *vector_f32::op_index(&raw mut target, edge as usize) as f64);
                if f > edges {
                    let bucket: u32 = f.wrapping_sub(CoverageMap::bucket_base(coverage)) % CoverageMap::kBuckets;
                    w *= if bucket == 0 { 0.0 } else { (*params).bucket };
                }
                if !vector_bool::empty(&raw const edge_focus) {
                    __bit_reference_vector_bool_1::op_assign___bit_reference_vector_bool_1_ref(
                        &mut vector_bool::op_index(&raw mut (*result.op_arrow()).in_focus_, f as usize),
                        vector_bool::op_index(&raw mut edge_focus, edge as usize),
                    );
                    // Optimized code features outside the focus keep their weight.
                    if !vector_bool::op_index(&raw mut edge_focus, edge as usize).to_bool()
                        && vector_bool::op_index(&raw mut region_kind, edge as usize).to_bool() != kOptimizedRegion
                    {
                        w *= (*params).unfocused;
                        // Without drop_unfocused, a code edge outside the focus still admits
                        // a program, with its lower weight.
                        if !(*params).drop_unfocused {
                            __bit_reference_vector_bool_1::op_assign(
                                &mut vector_bool::op_index(&raw mut (*result.op_arrow()).in_focus_, f as usize),
                                true,
                            );
                        }
                    }
                } else if !(*params).optimized_in_focus
                    && vector_bool::op_index(&raw mut region_kind, edge as usize).to_bool() == kOptimizedRegion
                    && !vector_bool::op_index(&raw mut (*result.op_arrow()).is_target_, f as usize).to_bool()
                {
                    __bit_reference_vector_bool_1::op_assign(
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
        _result.forget();
        result
    }
}

pub unsafe fn ReadTargetsFile(
    path: *const string,
    targets: *mut vector_pair_u32_f64,
    focus: *mut vector_pair_u32_u32,
    code_edges: *mut u32,
    error: *mut string,
) -> bool {
    let mut text = rt::room!(string);
    string::ctor(&raw mut text);
    let _text = rt::guard(&raw mut text);
    if !ReadFileToString(path, &raw mut text, error) {
        return false;
    }
    let mut json = rt::room!(JsonValue);
    JsonValue::ctor(&raw mut json);
    let _json = rt::guard(&raw mut json);
    if !JsonValue::Parse(string::to_string_view(&raw const text), &raw mut json, error) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_2.p(), path, c": ".as_ptr());
                    t_2.live()
                },
                error,
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
        };
        return false;
    }
    if JsonValue::GetInt(&raw const json, string_view { __data_: c"version".as_ptr(), __size_: 7 }, 0) != 1
        || !JsonValue::is_array(JsonValue::Get(
            &raw const json,
            string_view { __data_: c"targets".as_ptr(), __size_: 7 },
        ))
    {
        {
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_3.p(),
                path,
                c": not a targets file (version 1) of tools/change_targets.py".as_ptr(),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_3.live())
        };
        return false;
    }
    let file_edges =
        JsonValue::GetInt(&raw const json, string_view { __data_: c"code_edges".as_ptr(), __size_: 10 }, 0);
    *code_edges = if file_edges > 0 && file_edges <= 4294967295 { file_edges as u32 } else { 0 };
    let range_1: *const vector_JsonValue =
        JsonValue::as_array(JsonValue::Get(&raw const json, string_view { __data_: c"targets".as_ptr(), __size_: 7 }));
    for entry in rt::each(vector_JsonValue::begin(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
        let edge = JsonValue::GetInt(entry, string_view { __data_: c"edge".as_ptr(), __size_: 4 }, 0);
        let weight = JsonValue::GetNumber(entry, string_view { __data_: c"w".as_ptr(), __size_: 1 }, 1.0);
        if edge <= 0 || edge > 4294967295 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_4, string);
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
                string::__Cr_op_assign_string_ref_7549b(error, t_4.live())
            };
            return false;
        }
        vector_pair_u32_f64::emplace_back_u32_f64_ref(targets, &mut (edge as u32), &raw const weight);
    }
    let ranges: *const JsonValue = JsonValue::Get(
        JsonValue::Get(&raw const json, string_view { __data_: c"focus".as_ptr(), __size_: 5 }),
        string_view { __data_: c"ranges".as_ptr(), __size_: 6 },
    );
    if JsonValue::is_array(ranges) {
        let range_2: *const vector_JsonValue = JsonValue::as_array(ranges);
        for range in rt::each(vector_JsonValue::begin(range_2).__i_, vector_JsonValue::end_const(range_2).__i_) {
            if !JsonValue::is_array(range) || vector_JsonValue::size(JsonValue::as_array(range)) != 2 {
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, string);
                    rt::temp!(t_7, string);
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
                    string::__Cr_op_assign_string_ref_7549b(error, t_7.live())
                };
                return false;
            }
            let first = JsonValue::as_int(vector_JsonValue::op_index(JsonValue::as_array(range), 0));
            let last = JsonValue::as_int(vector_JsonValue::op_index(JsonValue::as_array(range), 1));
            if first <= 0 || last < first || last > 4294967295 {
                {
                    rt::temp!(t_11, string);
                    rt::temp!(t_12, string);
                    rt::temp!(t_10, string);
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
                    string::__Cr_op_assign_string_ref_7549b(error, t_10.live())
                };
                return false;
            }
            vector_pair_u32_u32::emplace_back_u32_u32(focus, &mut (first as u32), &mut (last as u32));
        }
    }
    true
}

// The weight of each coverage feature for the rarity strategy
// (corpus/corpus.cc). A feature is an edge or a hit count bucket of a watched
// edge (exec/coverage.h). The weight is
//
//   w(f) = region_weight(f) * (1 + target_boost * target(e)) * bucket_factor(f)
//          * focus_factor(f)
//
// where e is the edge of f. target(e) is the target weight of e: 1.0 for a
// changed line, 0.3 for a changed function, 0 for other edges (see
// tools/change_targets.py). bucket_factor(f) is `bucket` for a bucket feature
// and 1 for an edge. Bucket 0 (the edge ran once) repeats the edge bit, so
// its weight is 0.
//
// The focus is a set of code edges (for example, all edges of src/maglev/).
// With a focus, the focused features are the focus edges, the target edges and
// their buckets. Optimized code features are also focused when
// optimized_in_focus is true. Without a focus, all non-optimized and target
// features pass InFocus(). Optimized code features then pass InFocus() only
// when optimized_in_focus is true. focus_factor(f) is 1 for a feature in the
// focus and `unfocused` for non-optimized features outside a code-edge focus.
// The fuzzer keeps a new program only if it has a new feature in the focus
// (Fuzzer::KeepFocused).
//
// The fuzzer builds the table once, after the targets start, and publishes it
// with SetActive(). The rarity strategy reads it with Active(). Without a
// table, all weights are 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureWeights {
    pub weights_: vector_f32,
    pub is_target_: vector_bool,
    pub in_focus_: vector_bool,
    pub focus_: vector_pair_u32_u32,
    pub focus_edges_: u32,
    pub target_edges_: vector_u32,
    pub line_target_edges_: vector_u32,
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
        (*this).target_edges_ = vector_u32::new();
        (*this).line_target_edges_ = vector_u32::new();
        (*this).non_trivial_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u32::dtor(&raw mut (*this).line_target_edges_);
        vector_u32::dtor(&raw mut (*this).target_edges_);
        vector_pair_u32_u32::dtor(&raw mut (*this).focus_);
        vector_bool::dtor(&raw mut (*this).in_focus_);
        vector_bool::dtor(&raw mut (*this).is_target_);
        vector_f32::dtor(&raw mut (*this).weights_);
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
    // Whether optimized code features pass Fuzzer::KeepFocused. When false,
    // they only weigh in the rarity strategy, and a new program needs a new
    // non-optimized or target feature.
    pub optimized_in_focus: bool,
    // With a focus: whether Fuzzer::KeepFocused drops a new program whose new
    // code edges are all outside the focus. When false, such a program enters
    // the corpus, and the focus only lowers the weight of its edges
    // (`unfocused`).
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
    // Weight of feature `index` (1.0 outside the table).
    #[inline]
    pub unsafe fn Of(this: *const Self, index: u32) -> f64 {
        if (index as usize) < vector_f32::size(&raw const (*this).weights_) {
            *vector_f32::op_index_const(&raw const (*this).weights_, index as usize) as f64
        } else {
            1.0
        }
    }

    // True if feature `index` is a target edge or a bucket of a target edge.
    #[inline]
    pub unsafe fn IsTarget(this: *const Self, index: u32) -> bool {
        (index as usize) < vector_bool::size(&raw const (*this).is_target_)
            && vector_bool::op_index_const(&raw const (*this).is_target_, index as usize)
    }

    // True if there is a code-edge focus.
    #[inline]
    pub unsafe fn has_focus(this: *const Self) -> bool { !vector_pair_u32_u32::empty(&raw const (*this).focus_) }

    // True if InFocus filters corpus admission (a focus is active or
    // optimized_in_focus is false).
    #[inline]
    pub unsafe fn filters_admission(this: *const Self) -> bool { !vector_bool::empty(&raw const (*this).in_focus_) }

    // True if feature `index` passes corpus admission.
    #[inline]
    pub unsafe fn InFocus(this: *const Self, index: u32) -> bool {
        vector_bool::empty(&raw const (*this).in_focus_)
            || ((index as usize) < vector_bool::size(&raw const (*this).in_focus_)
                && vector_bool::op_index_const(&raw const (*this).in_focus_, index as usize))
    }

    // The focus edges (for the statistics).
    #[inline]
    pub unsafe fn focus(this: *const Self) -> *const vector_pair_u32_u32 { &raw const (*this).focus_ }

    #[inline]
    pub unsafe fn focus_edges(this: *const Self) -> u32 { (*this).focus_edges_ }

    // The target edges, sorted (for the statistics), and the subset on changed
    // lines (target weight 1 or more).
    #[inline]
    pub unsafe fn target_edges(this: *const Self) -> *const vector_u32 { &raw const (*this).target_edges_ }

    #[inline]
    pub unsafe fn line_target_edges(this: *const Self) -> *const vector_u32 { &raw const (*this).line_target_edges_ }
}
