// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/feature_weights.cc, experimental/redline/corpus/feature_weights.h

use crate::experimental::redline::base::file_util::read_file_to_string;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::exec::coverage::{CoverageMap, CoverageMapRegion};
use crate::include::v8_maybe::Destroy;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::string::{add, add_copy, add_copy_copy_str, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU32PairF64, VectorU32PairU32, vector};
use crate::src::base::lazy_instance::Construct;
use crate::src::copies::lib::vector::VectorBool;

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
/// features pass in_focus(). Optimized code features then pass in_focus() only
/// when optimized_in_focus is true. focus_factor(f) is 1 for a feature in the
/// focus and `unfocused` for non-optimized features outside a code-edge focus.
/// The fuzzer keeps a new program only if it has a new feature in the focus
/// (Fuzzer::keep_focused).
///
/// The fuzzer builds the table once, after the targets start, and publishes it
/// with set_active(). The rarity strategy reads it with active(). Without a
/// table, all weights are 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureWeights {
    pub weights: vector<f32, allocator<f32>>,
    pub is_target: VectorBool,
    pub in_focus: VectorBool,
    pub focus: VectorU32PairU32,
    pub focus_edges: u32,
    pub target_edges: vector<u32, allocator<u32>>,
    pub line_target_edges: vector<u32, allocator<u32>>,
    pub non_trivial: bool,
}

impl FeatureWeights {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).weights = vector::<f32, allocator<f32>>::new();
        (*this).is_target = VectorBool::new();
        (*this).in_focus = VectorBool::new();
        (*this).focus = VectorU32PairU32::new();
        (*this).focus_edges = 0;
        (*this).target_edges = vector::<u32, allocator<u32>>::new();
        (*this).line_target_edges = vector::<u32, allocator<u32>>::new();
        (*this).non_trivial = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).line_target_edges);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).target_edges);
        VectorU32PairU32::destroy(&raw mut (*this).focus);
        VectorBool::destroy(&raw mut (*this).in_focus);
        VectorBool::destroy(&raw mut (*this).is_target);
        vector::<f32, allocator<f32>>::destroy(&raw mut (*this).weights);
    }
}

rt::forward!(FeatureWeights as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FeatureWeights as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureWeightsParams {
    pub builtins: f64,
    pub optimized: f64,
    pub bucket: f64,
    pub target_boost: f64,
    pub unfocused: f64,
    /// Whether optimized code features pass Fuzzer::keep_focused. When false,
    /// they only weigh in the rarity strategy, and a new program needs a new
    /// non-optimized or target feature.
    pub optimized_in_focus: bool,
    /// With a focus: whether Fuzzer::keep_focused drops a new program whose new
    /// code edges are all outside the focus. When false, such a program enters
    /// the corpus, and the focus only lowers the weight of its edges
    /// (`unfocused`).
    pub drop_unfocused: bool,
}

impl FeatureWeightsParams {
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
    pub unsafe fn of(this: *const Self, index: u32) -> f64 {
        if (index as usize) < vector::<f32, allocator<f32>>::size(&raw const (*this).weights) {
            *vector::<f32, allocator<f32>>::index(&raw const (*this).weights, index as usize) as f64
        } else {
            1.0
        }
    }

    /// True if feature `index` is a target edge or a bucket of a target edge.
    #[inline]
    pub unsafe fn is_target(this: *const Self, index: u32) -> bool {
        (index as usize) < VectorBool::size(&raw const (*this).is_target)
            && VectorBool::index(&raw const (*this).is_target, index as usize)
    }

    /// True if there is a code-edge focus.
    #[inline]
    pub unsafe fn has_focus(this: *const Self) -> bool { !VectorU32PairU32::empty(&raw const (*this).focus) }

    /// True if in_focus filters corpus admission (a focus is active or
    /// optimized_in_focus is false).
    #[inline]
    pub unsafe fn filters_admission(this: *const Self) -> bool { !VectorBool::empty(&raw const (*this).in_focus) }

    /// True if feature `index` passes corpus admission.
    #[inline]
    pub unsafe fn in_focus(this: *const Self, index: u32) -> bool {
        VectorBool::empty(&raw const (*this).in_focus)
            || ((index as usize) < VectorBool::size(&raw const (*this).in_focus)
                && VectorBool::index(&raw const (*this).in_focus, index as usize))
    }

    /// The focus edges (for the statistics).
    #[inline]
    pub unsafe fn focus(this: *const Self) -> *const VectorU32PairU32 { &raw const (*this).focus }

    #[inline]
    pub unsafe fn focus_edges(this: *const Self) -> u32 { (*this).focus_edges }

    /// The target edges, sorted (for the statistics), and the subset on changed
    /// lines (target weight 1 or more).
    #[inline]
    pub unsafe fn target_edges(this: *const Self) -> *const vector<u32, allocator<u32>> {
        &raw const (*this).target_edges
    }

    #[inline]
    pub unsafe fn line_target_edges(this: *const Self) -> *const vector<u32, allocator<u32>> {
        &raw const (*this).line_target_edges
    }
}

pub static ACTIVE_WEIGHTS: rt::Global<AtomicPtr<*const FeatureWeights>> = rt::Global::zeroed();

impl FeatureWeights {
    /// The table that the rarity strategy uses (nullptr: all weights are 1).
    /// set_active() must be called before the workers start, and the table must
    /// stay alive until they stop.
    pub unsafe fn active() -> *const Self {
        __atomic_base::<*const Self, __cxx_atomic_base_impl<*const Self>>::load(
            ACTIVE_WEIGHTS.p() as *const __atomic_base<*const Self, __cxx_atomic_base_impl<*const Self>>,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    pub unsafe fn set_active(weights: *const Self) {
        __atomic_base::<*const Self, __cxx_atomic_base_impl<*const Self>>::store(
            ACTIVE_WEIGHTS.p() as *mut __atomic_base<*const Self, __cxx_atomic_base_impl<*const Self>>,
            weights,
            MEMORY_ORDER_RELEASE,
        );
    }

    /// `targets` maps edge indices to target weights (pairs of edge and weight).
    /// `focus` holds the focus edges (empty: no focus).
    pub unsafe fn build(
        coverage: *const CoverageMap,
        params: *const FeatureWeightsParams,
        targets: *const VectorU32PairF64,
        focus: *const VectorU32PairU32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut result = make_unique_2::<Self>();
        let _result = rt::guard(&raw mut result);
        let features = CoverageMap::num_edges(coverage);
        let edges = CoverageMap::real_edges(coverage);
        rt::scoped!(vector<f32, allocator<f32>>, region = vector::<f32, allocator<f32>>::with_n_and_x(edges as usize + 1, &1.0));
        // Whether each edge is an optimized code feature.
        let optimized_region = true;
        rt::object!(region_kind = VectorBool::construct_with_x(edges as usize + 1, &false));
        // With a focus: whether each edge is in the focus.
        rt::scoped!(VectorBool, edge_focus = VectorBool::new());
        if !VectorU32PairU32::empty(focus) {
            VectorBool::assign(&raw mut edge_focus, edges as usize + 1, &false);
        }
        let range = CoverageMap::regions(coverage);
        for r in rt::each(
            vector::<CoverageMapRegion, allocator<CoverageMapRegion>>::begin(range).__i,
            vector::<CoverageMapRegion, allocator<CoverageMapRegion>>::end(range).__i,
        ) {
            let mut w: f64 = 1.0;
            if (*r).kind == region_kind::BUILTINS {
                w = (*params).builtins;
            } else if (*r).kind == region_kind::OPTIMIZED {
                w = (*params).optimized;
            }
            let mut i: u32 = 0;
            while i < (*r).count {
                *vector::<f32, allocator<f32>>::index_mut(&raw mut region, (*r).first.wrapping_add(i) as usize) =
                    w as f32;
                if (*r).kind == region_kind::OPTIMIZED {
                    __bit_reference::<VectorBool>::assign(
                        &mut VectorBool::index_mut(region_kind, (*r).first.wrapping_add(i) as usize),
                        optimized_region,
                    );
                }
                if !VectorBool::empty(&raw const edge_focus)
                    && (*params).optimized_in_focus
                    && (*r).kind == region_kind::OPTIMIZED
                {
                    __bit_reference::<VectorBool>::assign(
                        &mut VectorBool::index_mut(&raw mut edge_focus, (*r).first.wrapping_add(i) as usize),
                        true,
                    );
                }
                i += 1;
            }
        }
        let mut begin = VectorU32PairU32::begin(focus);
        let end = VectorU32PairU32::end(focus);
        while !eq_wrap_iter_wrap_iter::<pair<u32, u32>>(begin, end) {
            let parts = begin.deref();
            let first = &raw const (*parts).first;
            let last = &raw const (*parts).second;
            let mut edge = (*first).max(1);
            while edge <= (*last).min(edges) {
                if !VectorBool::index_mut(&raw mut edge_focus, edge as usize).to_bool() {
                    let p = &raw mut (*result.arrow()).focus_edges;
                    *p = (*p).wrapping_add(1);
                }
                __bit_reference::<VectorBool>::assign(
                    &mut VectorBool::index_mut(&raw mut edge_focus, edge as usize),
                    true,
                );
                edge = edge.wrapping_add(1);
            }
            __wrap_iter::<*const pair<u32, u32>>::inc(&raw mut begin);
        }
        if (*result.arrow()).focus_edges != 0 {
            VectorU32PairU32::assign_x_pair(&raw mut (*result.arrow()).focus, focus);
        } else {
            VectorBool::clear(&raw mut edge_focus);
        }
        rt::scoped!(vector<f32, allocator<f32>>, target = vector::<f32, allocator<f32>>::with_n_and_x(edges as usize + 1, &0.0));
        let mut begin_2 = VectorU32PairF64::begin(targets);
        let end_2 = VectorU32PairF64::end(targets);
        while !eq_wrap_iter_wrap_iter::<pair<u32, f64>>(begin_2, end_2) {
            'next: {
                let parts = begin_2.deref();
                let mut edge = &raw const (*parts).first;
                let weight = &raw const (*parts).second;
                if *edge == 0 || *edge > edges {
                    break 'next;
                }
                *vector::<f32, allocator<f32>>::index_mut(&raw mut target, *edge as usize) =
                    rt::max(*vector::<f32, allocator<f32>>::index_mut(&raw mut target, *edge as usize), *weight as f32);
                if !VectorBool::empty(&raw const edge_focus) {
                    __bit_reference::<VectorBool>::assign(
                        &mut VectorBool::index_mut(&raw mut edge_focus, *edge as usize),
                        true,
                    );
                }
            }
            __wrap_iter::<*const pair<u32, f64>>::inc(&raw mut begin_2);
        }
        let mut edge: u32 = 1;
        while edge <= edges {
            if *vector::<f32, allocator<f32>>::index_mut(&raw mut target, edge as usize) > 0.0 {
                vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*result.arrow()).target_edges, edge);
            }
            if *vector::<f32, allocator<f32>>::index_mut(&raw mut target, edge as usize) >= 1.0 {
                vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*result.arrow()).line_target_edges, edge);
            }
            edge = edge.wrapping_add(1);
        }
        vector::<f32, allocator<f32>>::assign_usize_usize(
            &raw mut (*result.arrow()).weights,
            features as usize + 1,
            &1.0,
        );
        VectorBool::assign(&raw mut (*result.arrow()).is_target, features as usize + 1, &false);
        if !VectorBool::empty(&raw const edge_focus) {
            VectorBool::assign(&raw mut (*result.arrow()).in_focus, features as usize + 1, &false);
        } else if !(*params).optimized_in_focus {
            VectorBool::assign(&raw mut (*result.arrow()).in_focus, features as usize + 1, &true);
        }
        let mut f: u32 = 1;
        while f <= features {
            'next: {
                let mut edge = CoverageMap::edge_of(coverage, f);
                if edge == 0 {
                    break 'next;
                }
                // Only the code edge of a target is a target feature. Its hit count
                // buckets keep the boosted weight, but they change with most edits of a
                // program, and only large programs reach the high buckets.
                __bit_reference::<VectorBool>::assign(
                    &mut VectorBool::index_mut(&raw mut (*result.arrow()).is_target, f as usize),
                    f <= edges && *vector::<f32, allocator<f32>>::index_mut(&raw mut target, edge as usize) > 0.0,
                );
                let mut w = *vector::<f32, allocator<f32>>::index_mut(&raw mut region, edge as usize) as f64
                    * (1.0
                        + (*params).target_boost
                            * *vector::<f32, allocator<f32>>::index_mut(&raw mut target, edge as usize) as f64);
                if f > edges {
                    let bucket = f.wrapping_sub(CoverageMap::bucket_base(coverage)) % CoverageMap::BUCKETS;
                    w *= if bucket == 0 { 0.0 } else { (*params).bucket };
                }
                if !VectorBool::empty(&raw const edge_focus) {
                    __bit_reference::<VectorBool>::assign_vector(
                        &mut VectorBool::index_mut(&raw mut (*result.arrow()).in_focus, f as usize),
                        VectorBool::index_mut(&raw mut edge_focus, edge as usize),
                    );
                    // Optimized code features outside the focus keep their weight.
                    if !VectorBool::index_mut(&raw mut edge_focus, edge as usize).to_bool()
                        && VectorBool::index_mut(region_kind, edge as usize).to_bool() != optimized_region
                    {
                        w *= (*params).unfocused;
                        // Without drop_unfocused, a code edge outside the focus still admits
                        // a program, with its lower weight.
                        if !(*params).drop_unfocused {
                            __bit_reference::<VectorBool>::assign(
                                &mut VectorBool::index_mut(&raw mut (*result.arrow()).in_focus, f as usize),
                                true,
                            );
                        }
                    }
                } else if !(*params).optimized_in_focus
                    && VectorBool::index_mut(region_kind, edge as usize).to_bool() == optimized_region
                    && !VectorBool::index_mut(&raw mut (*result.arrow()).is_target, f as usize).to_bool()
                {
                    __bit_reference::<VectorBool>::assign(
                        &mut VectorBool::index_mut(&raw mut (*result.arrow()).in_focus, f as usize),
                        false,
                    );
                }
                *vector::<f32, allocator<f32>>::index_mut(&raw mut (*result.arrow()).weights, f as usize) = w as f32;
                if w != 1.0 {
                    (*result.arrow()).non_trivial = true;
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
pub unsafe fn read_targets_file(
    path: *const string,
    targets: *mut VectorU32PairF64,
    focus: *mut VectorU32PairU32,
    code_edges: *mut u32,
    error: *mut string,
) -> bool {
    rt::scoped!(string, text = string::new());
    if !read_file_to_string(path, &raw mut text, error) {
        return false;
    }
    rt::scoped!(JsonValue, json = JsonValue::new());
    if !JsonValue::parse(string::to_string_view(&raw const text), &raw mut json, error) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_copy(
                t_2.p(),
                {
                    add_copy_copy_str(t.p(), path, c": ".as_ptr());
                    t.live()
                },
                error,
            );
            string::assign_move(error, t_2.live());
        }
        return false;
    }
    if JsonValue::get_int(&raw const json, string_view::of(c"version"), 0) != 1
        || !JsonValue::is_array(JsonValue::get(&raw const json, string_view::of(c"targets")))
    {
        {
            rt::temp!(t, string);
            add_copy_copy_str(t.p(), path, c": not a targets file (version 1) of tools/change_targets.py".as_ptr());
            string::assign_move(error, t.live());
        }
        return false;
    }
    let file_edges = JsonValue::get_int(&raw const json, string_view::of(c"code_edges"), 0);
    *code_edges = if file_edges > 0 && file_edges <= 4294967295 { file_edges as u32 } else { 0 };
    let range_2 = JsonValue::as_array(JsonValue::get(&raw const json, string_view::of(c"targets")));
    for entry in rt::each(
        vector::<JsonValue, allocator<JsonValue>>::begin(range_2).__i,
        vector::<JsonValue, allocator<JsonValue>>::end(range_2).__i,
    ) {
        let edge = JsonValue::get_int(entry, string_view::of(c"edge"), 0);
        let weight = JsonValue::get_number(entry, string_view::of(c"w"), 1.0);
        if edge <= 0 || edge > 4294967295 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add(
                    t_3.p(),
                    {
                        add_copy_copy_str(t.p(), path, c": invalid target entry ".as_ptr());
                        t.live()
                    },
                    {
                        JsonValue::to_string(t_2.p(), entry);
                        t_2.live()
                    },
                );
                string::assign_move(error, t_3.live());
            }
            return false;
        }
        VectorU32PairF64::emplace_back::<u32, f64, u32, *const f64>(targets, edge as u32, weight);
    }
    let ranges = JsonValue::get(JsonValue::get(&raw const json, string_view::of(c"focus")), string_view::of(c"ranges"));
    if JsonValue::is_array(ranges) {
        let range_3 = JsonValue::as_array(ranges);
        for range in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range_3).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range_3).__i,
        ) {
            if !JsonValue::is_array(range)
                || vector::<JsonValue, allocator<JsonValue>>::size(JsonValue::as_array(range)) != 2
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add(
                        t_3.p(),
                        {
                            add_copy_copy_str(t.p(), path, c": invalid focus range ".as_ptr());
                            t.live()
                        },
                        {
                            JsonValue::to_string(t_2.p(), range);
                            t_2.live()
                        },
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
            let first =
                JsonValue::as_int(vector::<JsonValue, allocator<JsonValue>>::index(JsonValue::as_array(range), 0));
            let last =
                JsonValue::as_int(vector::<JsonValue, allocator<JsonValue>>::index(JsonValue::as_array(range), 1));
            if first <= 0 || last < first || last > 4294967295 {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add(
                        t_3.p(),
                        {
                            add_copy_copy_str(t.p(), path, c": invalid focus range ".as_ptr());
                            t.live()
                        },
                        {
                            JsonValue::to_string(t_2.p(), range);
                            t_2.live()
                        },
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
            VectorU32PairU32::emplace_back::<u32, u32, u32, u32>(focus, first as u32, last as u32);
        }
    }
    true
}
