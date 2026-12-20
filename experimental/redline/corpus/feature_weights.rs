// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/corpus/feature_weights.cc, experimental/redline/corpus/feature_weights.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::file_util::read_file_to_string;
use crate::experimental::redline::base::json_parser::{Construct, JsonValue};
use crate::experimental::redline::d8::cov::region_kind;
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::lib::atomic::{AtomicBaseFeatureWeights, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::iterator::{WrapIterU32PairPtr, WrapIterU32PairPtr_4, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{UniquePtrFeatureWeights, make_unique_2};
use crate::lib::string::{CharTraitsI8, add_move, add_move_move, add_str_string, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorCoverageMapRegion, VectorF32Allocator, VectorJsonValue, VectorU32Allocator, VectorU32PairAllocatorF64,
    VectorU32PairAllocatorU32,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;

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
    pub weights: VectorF32Allocator,
    pub is_target: VectorBoolAllocator,
    pub in_focus: VectorBoolAllocator,
    pub focus: VectorU32PairAllocatorU32,
    pub focus_edges: u32,
    pub target_edges: VectorU32Allocator,
    pub line_target_edges: VectorU32Allocator,
    pub non_trivial: bool,
}

impl FeatureWeights {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).weights = VectorF32Allocator::new();
        (*this).is_target = VectorBoolAllocator::new();
        (*this).in_focus = VectorBoolAllocator::new();
        (*this).focus = VectorU32PairAllocatorU32::new();
        (*this).focus_edges = 0;
        (*this).target_edges = VectorU32Allocator::new();
        (*this).line_target_edges = VectorU32Allocator::new();
        (*this).non_trivial = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).line_target_edges);
        VectorU32Allocator::destroy(&raw mut (*this).target_edges);
        VectorU32PairAllocatorU32::destroy(&raw mut (*this).focus);
        VectorBoolAllocator::destroy(&raw mut (*this).in_focus);
        VectorBoolAllocator::destroy(&raw mut (*this).is_target);
        VectorF32Allocator::destroy(&raw mut (*this).weights);
    }
}

impl Construct for FeatureWeights {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { FeatureWeights::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for FeatureWeights {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FeatureWeights::destroy(this) }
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
    pub unsafe fn of(this: *const Self, index: u32) -> f64 {
        if (index as usize) < VectorF32Allocator::size(&raw const (*this).weights) {
            *VectorF32Allocator::index_const(&raw const (*this).weights, index as usize) as f64
        } else {
            1.0
        }
    }

    /// True if feature `index` is a target edge or a bucket of a target edge.
    #[inline]
    pub unsafe fn is_target(this: *const Self, index: u32) -> bool {
        (index as usize) < VectorBoolAllocator::size(&raw const (*this).is_target)
            && VectorBoolAllocator::index_const(&raw const (*this).is_target, index as usize)
    }

    /// True if there is a code-edge focus.
    #[inline]
    pub unsafe fn has_focus(this: *const Self) -> bool { !VectorU32PairAllocatorU32::empty(&raw const (*this).focus) }

    /// True if in_focus filters corpus admission (a focus is active or
    /// optimized_in_focus is false).
    #[inline]
    pub unsafe fn filters_admission(this: *const Self) -> bool {
        !VectorBoolAllocator::empty(&raw const (*this).in_focus)
    }

    /// True if feature `index` passes corpus admission.
    #[inline]
    pub unsafe fn in_focus(this: *const Self, index: u32) -> bool {
        VectorBoolAllocator::empty(&raw const (*this).in_focus)
            || ((index as usize) < VectorBoolAllocator::size(&raw const (*this).in_focus)
                && VectorBoolAllocator::index_const(&raw const (*this).in_focus, index as usize))
    }

    /// The focus edges (for the statistics).
    #[inline]
    pub unsafe fn focus(this: *const Self) -> *const VectorU32PairAllocatorU32 { &raw const (*this).focus }

    #[inline]
    pub unsafe fn focus_edges(this: *const Self) -> u32 { (*this).focus_edges }

    /// The target edges, sorted (for the statistics), and the subset on changed
    /// lines (target weight 1 or more).
    #[inline]
    pub unsafe fn target_edges(this: *const Self) -> *const VectorU32Allocator { &raw const (*this).target_edges }

    #[inline]
    pub unsafe fn line_target_edges(this: *const Self) -> *const VectorU32Allocator {
        &raw const (*this).line_target_edges
    }
}

pub static ACTIVE_WEIGHTS: rt::Global<AtomicPtr<*const FeatureWeights>> = rt::Global::zeroed();

impl FeatureWeights {
    /// The table that the rarity strategy uses (nullptr: all weights are 1).
    /// set_active() must be called before the workers start, and the table must
    /// stay alive until they stop.
    pub unsafe fn active() -> *const Self {
        AtomicBaseFeatureWeights::load(ACTIVE_WEIGHTS.p() as *const AtomicBaseFeatureWeights, MEMORY_ORDER_ACQUIRE)
    }

    pub unsafe fn set_active(weights: *const Self) {
        AtomicBaseFeatureWeights::store(
            ACTIVE_WEIGHTS.p() as *mut AtomicBaseFeatureWeights,
            weights,
            MEMORY_ORDER_RELEASE,
        );
    }

    /// `targets` maps edge indices to target weights (pairs of edge and weight).
    /// `focus` holds the focus edges (empty: no focus).
    pub unsafe fn build(
        coverage: *const CoverageMap,
        params: *const FeatureWeightsParams,
        targets: *const VectorU32PairAllocatorF64,
        focus: *const VectorU32PairAllocatorU32,
    ) -> UniquePtrFeatureWeights {
        let mut result = make_unique_2::<Self>();
        let _result = rt::guard(&raw mut result);
        let features = CoverageMap::num_edges(coverage);
        let edges = CoverageMap::real_edges(coverage);
        rt::object!(region = VectorF32Allocator::construct_with_x(edges as usize + 1, &1.0));
        // Whether each edge is an optimized code feature.
        let optimized_region = true;
        rt::object!(region_kind = VectorBoolAllocator::construct_with_x(edges as usize + 1, &false));
        // With a focus: whether each edge is in the focus.
        rt::scoped!(VectorBoolAllocator, edge_focus = VectorBoolAllocator::new());
        if !VectorU32PairAllocatorU32::empty(focus) {
            VectorBoolAllocator::assign(&raw mut edge_focus, edges as usize + 1, &false);
        }
        let range = CoverageMap::regions(coverage);
        for r in
            rt::each(VectorCoverageMapRegion::begin_const(range).__i, VectorCoverageMapRegion::end_const(range).__i)
        {
            let mut w: f64 = 1.0;
            if (*r).kind == region_kind::BUILTINS {
                w = (*params).builtins;
            } else if (*r).kind == region_kind::OPTIMIZED {
                w = (*params).optimized;
            }
            let mut i: u32 = 0;
            while i < (*r).count {
                *VectorF32Allocator::index(region, (*r).first.wrapping_add(i) as usize) = w as f32;
                if (*r).kind == region_kind::OPTIMIZED {
                    __bit_reference::<VectorBoolAllocator>::assign(
                        &mut VectorBoolAllocator::index(region_kind, (*r).first.wrapping_add(i) as usize),
                        optimized_region,
                    );
                }
                if !VectorBoolAllocator::empty(&raw const edge_focus)
                    && (*params).optimized_in_focus
                    && (*r).kind == region_kind::OPTIMIZED
                {
                    __bit_reference::<VectorBoolAllocator>::assign(
                        &mut VectorBoolAllocator::index(&raw mut edge_focus, (*r).first.wrapping_add(i) as usize),
                        true,
                    );
                }
                i += 1;
            }
        }
        let mut begin = VectorU32PairAllocatorU32::begin_const(focus);
        let end = VectorU32PairAllocatorU32::end_const(focus);
        while !eq_wrap_iter_wrap_iter::<pair<u32, u32>>(begin, end) {
            let parts = begin.deref();
            let first = &raw const (*parts).first;
            let last = &raw const (*parts).second;
            let mut edge = (*first).max(1);
            while edge <= (*last).min(edges) {
                if !VectorBoolAllocator::index(&raw mut edge_focus, edge as usize).to_bool() {
                    let p = &raw mut (*result.arrow()).focus_edges;
                    *p = (*p).wrapping_add(1);
                }
                __bit_reference::<VectorBoolAllocator>::assign(
                    &mut VectorBoolAllocator::index(&raw mut edge_focus, edge as usize),
                    true,
                );
                edge = edge.wrapping_add(1);
            }
            WrapIterU32PairPtr_4::inc(&raw mut begin);
        }
        if (*result.arrow()).focus_edges != 0 {
            VectorU32PairAllocatorU32::assign_x_pair_vector(&raw mut (*result.arrow()).focus, focus);
        } else {
            VectorBoolAllocator::clear(&raw mut edge_focus);
        }
        rt::object!(target = VectorF32Allocator::construct_with_x(edges as usize + 1, &0.0));
        let mut begin_2 = VectorU32PairAllocatorF64::begin_const(targets);
        let end_2 = VectorU32PairAllocatorF64::end_const(targets);
        while !eq_wrap_iter_wrap_iter::<pair<u32, f64>>(begin_2, end_2) {
            'next: {
                let parts = begin_2.deref();
                let mut edge = &raw const (*parts).first;
                let weight = &raw const (*parts).second;
                if *edge == 0 || *edge > edges {
                    break 'next;
                }
                *VectorF32Allocator::index(target, *edge as usize) =
                    rt::max(*VectorF32Allocator::index(target, *edge as usize), *weight as f32);
                if !VectorBoolAllocator::empty(&raw const edge_focus) {
                    __bit_reference::<VectorBoolAllocator>::assign(
                        &mut VectorBoolAllocator::index(&raw mut edge_focus, *edge as usize),
                        true,
                    );
                }
            }
            WrapIterU32PairPtr::inc(&raw mut begin_2);
        }
        let mut edge: u32 = 1;
        while edge <= edges {
            if *VectorF32Allocator::index(target, edge as usize) > 0.0 {
                VectorU32Allocator::push_back(&raw mut (*result.arrow()).target_edges, edge);
            }
            if *VectorF32Allocator::index(target, edge as usize) >= 1.0 {
                VectorU32Allocator::push_back(&raw mut (*result.arrow()).line_target_edges, edge);
            }
            edge = edge.wrapping_add(1);
        }
        VectorF32Allocator::assign_usize(&raw mut (*result.arrow()).weights, features as usize + 1, &1.0);
        VectorBoolAllocator::assign(&raw mut (*result.arrow()).is_target, features as usize + 1, &false);
        if !VectorBoolAllocator::empty(&raw const edge_focus) {
            VectorBoolAllocator::assign(&raw mut (*result.arrow()).in_focus, features as usize + 1, &false);
        } else if !(*params).optimized_in_focus {
            VectorBoolAllocator::assign(&raw mut (*result.arrow()).in_focus, features as usize + 1, &true);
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
                __bit_reference::<VectorBoolAllocator>::assign(
                    &mut VectorBoolAllocator::index(&raw mut (*result.arrow()).is_target, f as usize),
                    f <= edges && *VectorF32Allocator::index(target, edge as usize) > 0.0,
                );
                let mut w = *VectorF32Allocator::index(region, edge as usize) as f64
                    * (1.0 + (*params).target_boost * *VectorF32Allocator::index(target, edge as usize) as f64);
                if f > edges {
                    let bucket = f.wrapping_sub(CoverageMap::bucket_base(coverage)) % CoverageMap::BUCKETS;
                    w *= if bucket == 0 { 0.0 } else { (*params).bucket };
                }
                if !VectorBoolAllocator::empty(&raw const edge_focus) {
                    __bit_reference::<VectorBoolAllocator>::assign_vector(
                        &mut VectorBoolAllocator::index(&raw mut (*result.arrow()).in_focus, f as usize),
                        VectorBoolAllocator::index(&raw mut edge_focus, edge as usize),
                    );
                    // Optimized code features outside the focus keep their weight.
                    if !VectorBoolAllocator::index(&raw mut edge_focus, edge as usize).to_bool()
                        && VectorBoolAllocator::index(region_kind, edge as usize).to_bool() != optimized_region
                    {
                        w *= (*params).unfocused;
                        // Without drop_unfocused, a code edge outside the focus still admits
                        // a program, with its lower weight.
                        if !(*params).drop_unfocused {
                            __bit_reference::<VectorBoolAllocator>::assign(
                                &mut VectorBoolAllocator::index(&raw mut (*result.arrow()).in_focus, f as usize),
                                true,
                            );
                        }
                    }
                } else if !(*params).optimized_in_focus
                    && VectorBoolAllocator::index(region_kind, edge as usize).to_bool() == optimized_region
                    && !VectorBoolAllocator::index(&raw mut (*result.arrow()).is_target, f as usize).to_bool()
                {
                    __bit_reference::<VectorBoolAllocator>::assign(
                        &mut VectorBoolAllocator::index(&raw mut (*result.arrow()).in_focus, f as usize),
                        false,
                    );
                }
                *VectorF32Allocator::index(&raw mut (*result.arrow()).weights, f as usize) = w as f32;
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
    path: *const basic_string<i8>,
    targets: *mut VectorU32PairAllocatorF64,
    focus: *mut VectorU32PairAllocatorU32,
    code_edges: *mut u32,
    error: *mut basic_string<i8>,
) -> bool {
    rt::object!(basic_string<i8>, text = <basic_string<i8>>::construct());
    if !read_file_to_string(path, text, error) {
        return false;
    }
    rt::object!(json = JsonValue::construct());
    if !JsonValue::parse(<basic_string<i8>>::to_string_view(text), json, error) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move(
                t_2.p(),
                {
                    add_str_string(t.p(), path, c": ".as_ptr());
                    t.live()
                },
                error,
            );
            <basic_string<i8>>::assign_move(error, t_2.live());
        }
        return false;
    }
    if JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"version".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        0,
    ) != 1
        || !JsonValue::is_array(JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"targets".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ))
    {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), path, c": not a targets file (version 1) of tools/change_targets.py".as_ptr());
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    let file_edges = JsonValue::get_int(
        json,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"code_edges".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        0,
    );
    *code_edges = if file_edges > 0 && file_edges <= 4294967295 { file_edges as u32 } else { 0 };
    let range = JsonValue::as_array(JsonValue::get(
        json,
        basic_string_view::<i8, CharTraitsI8> { __data: c"targets".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    for entry in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
        let edge = JsonValue::get_int(
            entry,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"edge".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            0,
        );
        let weight = JsonValue::get_number(
            entry,
            basic_string_view::<i8, CharTraitsI8> { __data: c"w".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            1.0,
        );
        if edge <= 0 || edge > 4294967295 || !isfinite_f64(weight) || weight < 0.0 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_move(
                    t_3.p(),
                    {
                        add_str_string(t.p(), path, c": invalid target entry ".as_ptr());
                        t.live()
                    },
                    {
                        JsonValue::to_string(t_2.p(), entry);
                        t_2.live()
                    },
                );
                <basic_string<i8>>::assign_move(error, t_3.live());
            }
            return false;
        }
        VectorU32PairAllocatorF64::emplace_back::<u32, f64, u32, *const f64>(targets, edge as u32, weight);
    }
    let ranges = JsonValue::get(
        JsonValue::get(
            json,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"focus".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ),
        basic_string_view::<i8, CharTraitsI8> { __data: c"ranges".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    if JsonValue::is_array(ranges) {
        let range_2 = JsonValue::as_array(ranges);
        for range in rt::each(VectorJsonValue::begin_const(range_2).__i, VectorJsonValue::end_const(range_2).__i) {
            if !JsonValue::is_array(range) || VectorJsonValue::size(JsonValue::as_array(range)) != 2 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_move(
                        t_3.p(),
                        {
                            add_str_string(t.p(), path, c": invalid focus range ".as_ptr());
                            t.live()
                        },
                        {
                            JsonValue::to_string(t_2.p(), range);
                            t_2.live()
                        },
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            let first = JsonValue::as_int(VectorJsonValue::index_const(JsonValue::as_array(range), 0));
            let last = JsonValue::as_int(VectorJsonValue::index_const(JsonValue::as_array(range), 1));
            if first <= 0 || last < first || last > 4294967295 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_move(
                        t_3.p(),
                        {
                            add_str_string(t.p(), path, c": invalid focus range ".as_ptr());
                            t.live()
                        },
                        {
                            JsonValue::to_string(t_2.p(), range);
                            t_2.live()
                        },
                    );
                    <basic_string<i8>>::assign_move(error, t_3.live());
                }
                return false;
            }
            VectorU32PairAllocatorU32::emplace_back::<u32, u32, u32, u32>(focus, first as u32, last as u32);
        }
    }
    true
}
