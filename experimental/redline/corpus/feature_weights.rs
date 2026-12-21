// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/feature_weights.cc, experimental/redline/corpus/feature_weights.h

use crate::experimental::redline::base::file_util::read_file_to_string;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::memory::make_unique_feature_weights;
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::{add_string_copy, add_string_string, add_string_string_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorU32PairF64, VectorU32PairU32, vector};
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.m().weights = vector::<f32, allocator<f32>>::new();
        self.m().is_target = VectorBool::new();
        self.m().in_focus = VectorBool::new();
        self.m().focus = VectorU32PairU32::new();
        self.m().focus_edges = 0;
        self.m().target_edges = vector::<u32, allocator<u32>>::new();
        self.m().line_target_edges = vector::<u32, allocator<u32>>::new();
        self.m().non_trivial = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.line_target_edges.destroy();
        self.target_edges.destroy();
        self.focus.destroy();
        self.in_focus.destroy();
        self.is_target.destroy();
        self.weights.destroy();
    }
}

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
    pub unsafe fn of(&self, index: u32) -> f64 {
        if (index as usize) < self.weights.size() { *self.weights.index(index as usize) as f64 } else { 1.0 }
    }

    /// True if feature `index` is a target edge or a bucket of a target edge.
    #[inline]
    pub unsafe fn is_target(&self, index: u32) -> bool {
        (index as usize) < self.is_target.size() && self.is_target.index(index as usize)
    }

    /// True if there is a code-edge focus.
    #[inline]
    pub unsafe fn has_focus(&self) -> bool { !self.focus.empty() }

    /// True if in_focus filters corpus admission (a focus is active or
    /// optimized_in_focus is false).
    #[inline]
    pub unsafe fn filters_admission(&self) -> bool { !self.in_focus.empty() }

    /// True if feature `index` passes corpus admission.
    #[inline]
    pub unsafe fn in_focus(&self, index: u32) -> bool {
        self.in_focus.empty() || ((index as usize) < self.in_focus.size() && self.in_focus.index(index as usize))
    }

    /// The focus edges (for the statistics).
    #[inline]
    pub unsafe fn focus(&self) -> Ptr<VectorU32PairU32> { self.focus.p() }

    #[inline]
    pub unsafe fn focus_edges(&self) -> u32 { self.focus_edges }

    /// The target edges, sorted (for the statistics), and the subset on changed
    /// lines (target weight 1 or more).
    #[inline]
    pub unsafe fn target_edges(&self) -> Ptr<vector<u32, allocator<u32>>> { self.target_edges.p() }

    #[inline]
    pub unsafe fn line_target_edges(&self) -> Ptr<vector<u32, allocator<u32>>> { self.line_target_edges.p() }
}

pub static ACTIVE_WEIGHTS: rt::Global<AtomicPtr<Ptr<FeatureWeights>>> = rt::Global::zeroed();

impl FeatureWeights {
    /// The table that the rarity strategy uses (nullptr: all weights are 1).
    /// set_active() must be called before the workers start, and the table must
    /// stay alive until they stop.
    pub unsafe fn active() -> Ptr<Self> { ACTIVE_WEIGHTS.p().load(MEMORY_ORDER_ACQUIRE) }

    pub unsafe fn set_active(weights: Ptr<Self>) { ACTIVE_WEIGHTS.p().store(weights, MEMORY_ORDER_RELEASE); }

    /// `targets` maps edge indices to target weights (pairs of edge and weight).
    /// `focus` holds the focus edges (empty: no focus).
    pub unsafe fn build(
        coverage: Ptr<CoverageMap>,
        params: Ptr<FeatureWeightsParams>,
        targets: Ptr<VectorU32PairF64>,
        focus: Ptr<VectorU32PairU32>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut result = make_unique_feature_weights();
        let _result = rt::guard(result.p());
        let features = coverage.num_edges();
        let edges = coverage.real_edges();
        rt::scoped!(vector<f32, allocator<f32>>, region = vector::<f32, allocator<f32>>::with_n_and_value_2(edges as usize + 1, Ptr::to(&mut 1.0)));
        // Whether each edge is an optimized code feature.
        let optimized_region = true;
        rt::object!(region_kind = VectorBool::construct_with_bool(edges as usize + 1, Ptr::to(&mut false)));
        // With a focus: whether each edge is in the focus.
        rt::scoped!(VectorBool, edge_focus = VectorBool::new());
        if !focus.empty() {
            edge_focus.assign(edges as usize + 1, Ptr::to(&mut false));
        }
        let range = coverage.regions();
        for r in rt::each(range.begin().__i, range.end().__i) {
            let mut w: f64 = 1.0;
            if r.kind == region_kind::BUILTINS {
                w = params.builtins;
            } else if r.kind == region_kind::OPTIMIZED {
                w = params.optimized;
            }
            let mut i: u32 = 0;
            while i < r.count {
                *region.index_mut(r.first.wrapping_add(i) as usize).m() = w as f32;
                if r.kind == region_kind::OPTIMIZED {
                    Ptr::to(&mut region_kind.index_mut(r.first.wrapping_add(i) as usize)).assign(optimized_region);
                }
                if !edge_focus.empty() && params.optimized_in_focus && r.kind == region_kind::OPTIMIZED {
                    Ptr::to(&mut edge_focus.index_mut(r.first.wrapping_add(i) as usize)).assign(true);
                }
                i += 1;
            }
        }
        let begin = focus.begin();
        let end = focus.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let first = parts.first.p();
            let last = parts.second.p();
            let mut edge = (*first).max(1);
            while edge <= (*last).min(edges) {
                if !edge_focus.index_mut(edge as usize).to_bool() {
                    let p = result.focus_edges.p();
                    *p.m() = (*p).wrapping_add(1);
                }
                Ptr::to(&mut edge_focus.index_mut(edge as usize)).assign(true);
                edge = edge.wrapping_add(1);
            }
            begin.inc();
        }
        if result.focus_edges != 0 {
            result.focus.assign_value_pair(focus);
        } else {
            edge_focus.clear();
        }
        rt::scoped!(vector<f32, allocator<f32>>, target = vector::<f32, allocator<f32>>::with_n_and_value_2(edges as usize + 1, Ptr::to(&mut 0.0)));
        let begin_2 = targets.begin();
        let end_2 = targets.end();
        while !eq_wrap_iter(begin_2, end_2) {
            'next: {
                let parts = begin_2.deref();
                let mut edge = parts.first.p();
                let weight = parts.second.p();
                if *edge == 0 || *edge > edges {
                    break 'next;
                }
                *target.index_mut(*edge as usize).m() = rt::max(*target.index_mut(*edge as usize), *weight as f32);
                if !edge_focus.empty() {
                    Ptr::to(&mut edge_focus.index_mut(*edge as usize)).assign(true);
                }
            }
            begin_2.inc();
        }
        let mut edge: u32 = 1;
        while edge <= edges {
            if *target.index_mut(edge as usize) > 0.0 {
                result.target_edges.push_back_copy(edge);
            }
            if *target.index_mut(edge as usize) >= 1.0 {
                result.line_target_edges.push_back_copy(edge);
            }
            edge = edge.wrapping_add(1);
        }
        result.weights.assign_usize(features as usize + 1, Ptr::to(&mut 1.0));
        result.is_target.assign(features as usize + 1, Ptr::to(&mut false));
        if !edge_focus.empty() {
            result.in_focus.assign(features as usize + 1, Ptr::to(&mut false));
        } else if !params.optimized_in_focus {
            result.in_focus.assign(features as usize + 1, Ptr::to(&mut true));
        }
        let mut f: u32 = 1;
        while f <= features {
            'next: {
                let mut edge = coverage.edge_of(f);
                if edge == 0 {
                    break 'next;
                }
                // Only the code edge of a target is a target feature. Its hit count
                // buckets keep the boosted weight, but they change with most edits of a
                // program, and only large programs reach the high buckets.
                Ptr::to(&mut result.is_target.index_mut(f as usize))
                    .assign(f <= edges && *target.index_mut(edge as usize) > 0.0);
                let mut w = *region.index_mut(edge as usize) as f64
                    * (1.0 + params.target_boost * *target.index_mut(edge as usize) as f64);
                if f > edges {
                    let bucket = f.wrapping_sub(coverage.bucket_base()) % CoverageMap::BUCKETS;
                    w *= if bucket == 0 { 0.0 } else { params.bucket };
                }
                if !edge_focus.empty() {
                    Ptr::to(&mut result.in_focus.index_mut(f as usize))
                        .assign_vector(edge_focus.index_mut(edge as usize));
                    // Optimized code features outside the focus keep their weight.
                    if !edge_focus.index_mut(edge as usize).to_bool()
                        && region_kind.index_mut(edge as usize).to_bool() != optimized_region
                    {
                        w *= params.unfocused;
                        // Without drop_unfocused, a code edge outside the focus still admits
                        // a program, with its lower weight.
                        if !params.drop_unfocused {
                            Ptr::to(&mut result.in_focus.index_mut(f as usize)).assign(true);
                        }
                    }
                } else if !params.optimized_in_focus
                    && region_kind.index_mut(edge as usize).to_bool() == optimized_region
                    && !result.is_target.index_mut(f as usize).to_bool()
                {
                    Ptr::to(&mut result.in_focus.index_mut(f as usize)).assign(false);
                }
                *result.weights.index_mut(f as usize).m() = w as f32;
                if w != 1.0 {
                    result.m().non_trivial = true;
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
    path: Ptr<string>,
    targets: Ptr<VectorU32PairF64>,
    focus: Ptr<VectorU32PairU32>,
    code_edges: Ptr<u32>,
    error: Ptr<string>,
) -> bool {
    rt::scoped!(string, text = string::new());
    if !read_file_to_string(path, text.p(), error) {
        return false;
    }
    rt::scoped!(JsonValue, json = JsonValue::new());
    if !JsonValue::parse(text.to_basic_string_view(), json.p(), error) {
        {
            rt::object!(string, t = add_string_copy(path, c": ".p()));
            rt::object!(string, t_2 = add_string_string_copy(t, error));
            error.assign_move(t_2);
        }
        return false;
    }
    if json.get_int(string_view::of(c"version"), 0) != 1 || !json.get(string_view::of(c"targets")).is_array() {
        {
            rt::object!(
                string,
                t = add_string_copy(path, c": not a targets file (version 1) of tools/change_targets.py".p())
            );
            error.assign_move(t);
        }
        return false;
    }
    let file_edges = json.get_int(string_view::of(c"code_edges"), 0);
    *code_edges.m() = if file_edges > 0 && file_edges <= 4294967295 { file_edges as u32 } else { 0 };
    let range_2 = json.get(string_view::of(c"targets")).as_array();
    for entry in rt::each(range_2.begin().__i, range_2.end().__i) {
        let edge = entry.get_int(string_view::of(c"edge"), 0);
        let weight = entry.get_number(string_view::of(c"w"), 1.0);
        if edge <= 0 || edge > 4294967295 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::object!(string, t = add_string_copy(path, c": invalid target entry ".p()));
                rt::object!(string, t_2 = entry.to_string());
                rt::object!(string, t_3 = add_string_string(t, t_2));
                error.assign_move(t_3);
            }
            return false;
        }
        targets.emplace_back_with_2_args::<u32, Ptr<f64>, _, _>(edge as u32, weight);
    }
    let ranges = json.get(string_view::of(c"focus")).get(string_view::of(c"ranges"));
    if ranges.is_array() {
        let range_3 = ranges.as_array();
        for range in rt::each(range_3.begin().__i, range_3.end().__i) {
            if !range.is_array() || range.as_array().size() != 2 {
                {
                    rt::object!(string, t = add_string_copy(path, c": invalid focus range ".p()));
                    rt::object!(string, t_2 = range.to_string());
                    rt::object!(string, t_3 = add_string_string(t, t_2));
                    error.assign_move(t_3);
                }
                return false;
            }
            let first = range.as_array().index(0).as_int();
            let last = range.as_array().index(1).as_int();
            if first <= 0 || last < first || last > 4294967295 {
                {
                    rt::object!(string, t = add_string_copy(path, c": invalid focus range ".p()));
                    rt::object!(string, t_2 = range.to_string());
                    rt::object!(string, t_3 = add_string_string(t, t_2));
                    error.assign_move(t_3);
                }
                return false;
            }
            focus.emplace_back_with_2_args::<u32, u32, _, _>(first as u32, last as u32);
        }
    }
    true
}
