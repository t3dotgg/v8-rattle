// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/inlining-tree.h

use crate::lib::compare::{CmpUnspecifiedParam, lt};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{eq_tree_const_iterator, ne, ne_tree_const_iterator};
use crate::lib::queue::PriorityQueueInliningTree;
use crate::lib::unordered_map::eq;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::VectorU32PairCallTargetVector;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::vector::Vector;
use crate::src::copies::lib::math::pow_value_i32;
use crate::src::copies::lib::utility::cmp_f64;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CALL_REF, EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT,
    EXPR_RETURN_CALL_REF, WasmOpcode,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap, ZoneMapLess};
use rt::{Place as _, Ptr, Text as _};

/// Represents a tree of inlining decisions.
/// A node in the tree represents a function frame, and `function_calls`
/// represent all direct/call_ref/call_indirect function calls in this frame.
/// Each element of `function_calls` is itself a `Vector` of `InliningTree`s,
/// corresponding to the different speculative candidates for a
/// call_ref/call_indirect; for a direct call, it has a single element.
/// If a transitive element of `function_calls` has its `is_inlined` field set,
/// it should be inlined into the caller.
/// We have this additional datastructure for Turboshaft, since nodes in the
/// Turboshaft IR aren't easily expanded incrementally, so all the inlining
/// decisions are already made before graph building on this abstracted form of
/// the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTree {
    pub data: Ptr<InliningTreeData>,
    pub mode: InliningTreeMode,
    pub function_index: u32,
    pub relative_call_count: f64,
    pub wire_byte_size: i32,
    pub is_inlined: bool,
    pub feedback_found: bool,
    pub function_calls: Vector<Vector<Ptr<InliningTree>>>,
    pub function_calls_map: ZoneMap<u32, Vector<Ptr<InliningTree>>>,
    pub has_non_inlineable_targets: Vector<bool>,
    pub has_non_inlineable_targets_map: ZoneMapLess<u32, bool>,
    pub depth: u32,
    /// For tracing.
    pub caller_index: u32,
    pub feedback_slot: i32,
    pub case: i32,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InliningTreeMode {
    Uninitialized,
    Vector,
    Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTreeData {
    pub zone: Ptr<Zone>,
    pub module: Ptr<WasmModule>,
    pub wire_bytes: Ptr<WireBytesStorage>,
    pub max_growth_factor: f64,
    pub budget_cap: usize,
    pub budget_cap_for_hot_calls: usize,
    pub topmost_caller_index: u32,
    /// How many bytes of its own Liftoff code the topmost caller executes per
    /// invocation, on average. Zero if unknown, i.e., if the topmost caller gets
    /// optimized for another reason than its tiering budget.
    pub work_per_invocation: f64,
}

impl InliningTreeData {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        wire_bytes: Ptr<WireBytesStorage>,
        topmost_caller_index: u32,
    ) {
        self.m().zone = zone;
        self.m().module = module;
        self.m().wire_bytes = wire_bytes;
        self.m().topmost_caller_index = topmost_caller_index;
        self.m().work_per_invocation = 0.0;
        let scaled = InliningTree::budget_scale_factor(module);
        // We found experimentally that we need to allow a larger growth factor
        // for Turboshaft to achieve similar inlining decisions as in Turbofan;
        // presumably because some functions that have a small wire size of their
        // own still need to be allowed to inline some callees.
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let turboshaft_adjustment: i32 = 2;
        let high_growth = (V8_FLAGS.wasm_inlining_factor.to_value() as i32).wrapping_add(turboshaft_adjustment);
        // A value of 1 would be equivalent to disabling inlining entirely.
        let lowest_useful_value: i32 = 2;
        let low_growth = lowest_useful_value.max(high_growth.wrapping_sub(3));
        self.m().max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        // The {wasm_inlining_budget} value has been tuned for Turbofan node
        // counts. Turboshaft looks at wire bytes instead, and on average there
        // are about 0.74 TF nodes per wire byte, so we apply a small factor to
        // account for the difference, so we get similar inlining decisions in
        // both compilers.
        // TODO(jkummerow): When TF is gone, remove this factor by folding it
        // into the flag's default value.
        let turboshaft_correction_factor: f64 = 1.2;
        let high_cap = V8_FLAGS.wasm_inlining_budget.to_value() as f64 * turboshaft_correction_factor;
        let low_cap = high_cap / 1e01;
        self.m().budget_cap = rt::f64_to_usize(low_cap * (1.0 - scaled) + high_cap * scaled);
        self.m().budget_cap_for_hot_calls = rt::f64_to_usize(high_cap);
    }
}

impl InliningTree {
    #[inline]
    pub unsafe fn create_root(
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        wire_bytes: Ptr<WireBytesStorage>,
        function_index: u32,
    ) -> Ptr<Self> {
        // Relative call count
        // Wire byte size. `0` causes the root node to always get
        // expanded, regardless of budget.
        // Caller, feedback slot, case.
        // Inlining depth.
        let tree = zone.make_inlining_tree(
            zone.make_inlining_tree_data(zone, module, wire_bytes, function_index),
            function_index,
            1.0,
            0,
            u32::MAX,
            -1,
            -1,
            0,
        );
        tree.fully_expand();
        tree
    }

    /// This should stay roughly in sync with the full logic below, but not rely
    /// on having observed any call counts. Since it therefore can't simulate
    /// regular behavior accurately anyway, it may be a very coarse approximation.
    #[inline]
    pub unsafe fn no_liftoff_budget(module: Ptr<WasmModule>, func_index: u32) -> i32 {
        let wirebytes = module.functions.index(func_index as usize).code.length() as usize;
        let scaled = Self::budget_scale_factor(module);
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let turboshaft_adjustment: i32 = 2;
        let high_growth = (V8_FLAGS.wasm_inlining_factor.to_value() as i32).wrapping_add(turboshaft_adjustment);
        let lowest_useful_value: i32 = 2;
        let low_growth = lowest_useful_value.max(high_growth.wrapping_sub(3));
        let max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        (V8_FLAGS.wasm_inlining_min_budget.to_value() as i32).max(rt::f64_to_i32(max_growth_factor * wirebytes as f64))
    }

    #[inline]
    pub unsafe fn score(&self) -> f64 {
        // '0' can only happen for imported functions. Every valid declared
        // function has to have size at least 2 (locals count, EXPR_END).
        rt::dcheck!(!(self.wire_byte_size == 0) || self.function_index < self.data.module.num_imported_functions);
        if self.wire_byte_size == 0 { 0.0 } else { self.relative_call_count / self.wire_byte_size as f64 }
    }

    /// TODO(dlehmann,manoskouk): We are running into this limit, e.g., for the
    /// "argon2-wasm" benchmark.
    /// IIUC, this limit is in place because of the encoding of inlining IDs in
    /// a 6-bit bitfield in Turboshaft IR, which we should revisit.
    pub const MAX_INLINED_COUNT: i32 = 60;

    /// Limit the nesting depth of inlining. Inlining decisions are based on call
    /// counts. A small function with high call counts that is called recursively
    /// would be inlined until all budget is used.
    /// TODO(14108): This still might not lead to ideal results. Other options
    /// could be explored like penalizing nested inlinees.
    pub const MAX_INLINING_NESTING_DEPTH: u32 = 7;

    #[inline]
    pub unsafe fn function_calls(&self) -> Vector<Vector<Ptr<Self>>> { self.function_calls }

    #[inline]
    pub unsafe fn function_calls_map(&self) -> Ptr<ZoneMap<u32, Vector<Ptr<Self>>>> { self.function_calls_map.p() }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(&self) -> Vector<bool> { self.has_non_inlineable_targets }

    #[inline]
    pub unsafe fn has_non_inlineable_targets_map(&self) -> Ptr<ZoneMapLess<u32, bool>> {
        self.has_non_inlineable_targets_map.p()
    }

    #[inline]
    pub unsafe fn feedback_found(&self) -> bool { self.feedback_found }

    #[inline]
    pub unsafe fn is_inlined(&self) -> bool { self.is_inlined }

    #[inline]
    pub unsafe fn function_index(&self) -> u32 { self.function_index }

    #[inline]
    pub unsafe fn mode(&self) -> InliningTreeMode { self.mode }

    #[inline]
    pub unsafe fn budget_scale_factor(module: Ptr<WasmModule>) -> f64 {
        // If there are few small functions, that indicates that the toolchain
        // already performed significant inlining, so we reduce the budget
        // significantly as further inlining has diminishing benefits.
        // For both major knobs, we apply a smoothened step function based on
        // the module's percentage of small functions (sfp):
        //   sfp <= 25%: use "low" budget
        //   sfp >= 50%: use "high" budget
        //   25% < sfp < 50%: interpolate linearly between both budgets.
        let small_function_percentage =
            module.num_small_functions.to_value() as f64 * 100.0 / module.num_declared_functions as f64;
        if small_function_percentage <= 25.0 {
            0.0
        } else if small_function_percentage >= 5e01 {
            1.0
        } else {
            (small_function_percentage - 25.0) / 25.0
        }
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        shared: Ptr<InliningTreeData>,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) {
        self.m().data = shared;
        self.m().mode = InliningTreeMode::Uninitialized;
        self.m().function_index = function_index;
        self.m().relative_call_count = relative_call_count;
        self.m().wire_byte_size = wire_byte_size;
        self.m().is_inlined = false;
        self.m().feedback_found = false;
        self.m().function_calls = Vector::<Vector<Ptr<Self>>>::new();
        self.function_calls_map.construct(shared.zone);
        self.m().has_non_inlineable_targets = Vector::<bool>::new();
        self.has_non_inlineable_targets_map.construct(shared.zone);
        self.m().depth = depth;
        self.m().caller_index = caller_index;
        self.m().feedback_slot = feedback_slot;
        self.m().case = the_case;
    }

    /// Mark this function call as inline and initialize `function_calls` based
    /// on the `module->type_feedback`.
    pub unsafe fn inline(&self) {
        self.m().is_inlined = true;
        let feedback_map = self.data.module.type_feedback.feedback_for_function.p();
        let feedback_it = feedback_map.find_mut_3(self.function_index.p());
        if !eq(feedback_it, feedback_map.end_mut()) {
            // Feedback found. Populate the `function_calls` vector with child nodes.
            let feedback = feedback_it.second.p();
            let type_feedback = Vector::from_span(feedback.feedback_vector.as_span());
            if !type_feedback.empty() {
                // DCHECK_EQ(type_feedback.size(), feedback.call_targets.size());
                self.m().feedback_found = true;
                self.m().mode = InliningTreeMode::Vector;
                self.m().function_calls = self.data.zone.allocate_vector::<Vector<Ptr<Self>>>(type_feedback.size());
                self.m().has_non_inlineable_targets = self.data.zone.allocate_vector::<bool>(type_feedback.size());
                for i in 0..type_feedback.size() {
                    *self.function_calls.index(i).m() =
                        self.data.zone.allocate_vector::<Ptr<Self>>(type_feedback.index(i).num_cases() as usize);
                    *self.has_non_inlineable_targets.index(i).m() = type_feedback.index(i).has_non_inlineable_targets();
                    let mut the_case: i32 = 0;
                    while the_case < type_feedback.index(i).num_cases() {
                        let callee_index = type_feedback.index(i).function_index(the_case) as u32;
                        let relative_call_count: f64 = if feedback.num_invocations != 0 {
                            type_feedback.index(i).call_count(the_case) as f64 / feedback.num_invocations as f64
                        } else {
                            0.0
                        };
                        // Propagate relative call counts into the nested InliningTree.
                        *self.function_calls.index(i).index(the_case as usize).m() = self.data.zone.make_inlining_tree(
                            self.data,
                            callee_index,
                            relative_call_count * self.relative_call_count,
                            self.data.module.functions.index(callee_index as usize).code.length() as i32,
                            self.function_index,
                            i as i32,
                            the_case,
                            self.depth.wrapping_add(1),
                        );
                        the_case += 1;
                    }
                }
                return;
            }
        }
        // No feedback found. If the feature is enabled, populate
        // `function_calls_map` based on compilation hints.
        if V8_FLAGS.wasm_compilation_hints.to_value() {
            let instruction_frequencies_it = self.data.module.instruction_frequencies.find(self.function_index.p());
            if eq_tree_const_iterator(instruction_frequencies_it, self.data.module.instruction_frequencies.end()) {
                return;
            }
            let instruction_frequencies = instruction_frequencies_it.arrow().second.p();
            let mut call_targets: Ptr<VectorU32PairCallTargetVector> = Ptr::null();
            let call_targets_it = self.data.module.call_targets.find(self.function_index.p());
            if ne_tree_const_iterator(call_targets_it, self.data.module.call_targets.end()) {
                call_targets = call_targets_it.arrow().second.p();
            }
            self.m().feedback_found = true;
            self.m().mode = InliningTreeMode::Map;
            let wire_bytes =
                self.data.wire_bytes.get_code(self.data.module.functions.index(self.function_index as usize).code);
            rt::scoped!(Decoder, decoder = Decoder::new(wire_bytes, 0));
            let mut call_targets_index: usize = 0;
            let mut instruction_frequencies_index: i32 = -1;
            let begin = instruction_frequencies.begin();
            let end = instruction_frequencies.end();
            'outer: while !eq_wrap_iter(begin, end) {
                'next: {
                    let pair { first: mut offset, second: frequency } = *begin.deref();
                    instruction_frequencies_index = instruction_frequencies_index.wrapping_add(1);
                    if frequency == 0 {
                        // "Never optimize" hint.
                        break 'next;
                    }
                    rt::object!(call_targets_for_call_site = CallTargetVector::construct());
                    decoder.consume_bytes(offset.wrapping_sub(decoder.pc_offset()), c"skip".p());
                    // Break if {offset} points past the end of the function.
                    if !decoder.more() {
                        if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                            printf(
                                c"(function %d: instruction-hint offset %d OOB, ignoring the rest)\n".p(),
                                rt::va!(self.function_index, offset),
                            );
                        }
                        break 'outer;
                    }
                    match decoder.consume_u8(c"uint8_t".p()) as WasmOpcode {
                        EXPR_CALL_FUNCTION | EXPR_RETURN_CALL => 'switch: {
                            // For direct calls, find the call target in the wire bytes.
                            let mut function_index = decoder.consume_u32v(c"function index".p());
                            if decoder.failed() {
                                if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                    printf(
                                        c"(function %d: reached end of function, ignoring the rest of the hints)".p(),
                                        rt::va!(self.function_index),
                                    );
                                }
                                break 'switch;
                            }
                            if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                printf(
                                    c"(function %d: found direct call to %d at offset %d)\n".p(),
                                    rt::va!(self.function_index, function_index, offset),
                                );
                            }
                            call_targets_for_call_site
                                .emplace_back_3::<u32, _, u32>(function_index.p(), Ptr::to(&mut 100));
                        }
                        EXPR_CALL_INDIRECT
                        | EXPR_RETURN_CALL_INDIRECT
                        | EXPR_CALL_REF
                        | EXPR_RETURN_CALL_REF => 'switch: {
                            if call_targets.is_null() {
                                if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                    printf(
                                        c"(function %d: no call targets, skipping instruction frequencies)\n".p(),
                                        rt::va!(self.function_index),
                                    );
                                }
                                // No call targets, do not inline.
                                break 'switch;
                            }
                            // Find the call targets vector that corresponds to this offset.
                            // Both call_targets and instruction_frequencies are ordered by
                            // offset.
                            while call_targets_index < call_targets.size()
                                && call_targets.index(call_targets_index).first < offset
                            {
                                if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                    printf(c"(function %d: no instruction frequencies or direct call at offset %d, skipping call targets)\n".p(), rt::va!(self.function_index, offset));
                                }
                                call_targets_index += 1;
                            }
                            // Did not find call targets.
                            if call_targets_index >= call_targets.size()
                                || call_targets.index(call_targets_index).first != offset
                            {
                                if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                    printf(c"(function %d: no call targets at offset %d, skipping instruction frequencies)\n".p(), rt::va!(self.function_index, offset));
                                }
                                break 'switch;
                            }
                            if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                printf(
                                    c"(function %d: found indirect call at offset %d)\n".p(),
                                    rt::va!(self.function_index, offset),
                                );
                            }
                            call_targets_for_call_site.assign(call_targets.index(call_targets_index).second.p());
                        }
                        _ => {
                            if V8_FLAGS.trace_wasm_compilation_hints.to_value() {
                                printf(
                                    c"(function %d: hint at offset %d does not map to a call instruction, ignoring)\n"
                                        .p(),
                                    rt::va!(self.function_index, offset),
                                );
                            }
                        }
                    }
                    if decoder.failed() {
                        break 'outer;
                    }
                    if call_targets_for_call_site.empty() {
                        break 'next;
                    }
                    let mut has_non_inlineable_targets = false;
                    let mut function_calls =
                        self.data.zone.allocate_vector::<Ptr<Self>>(call_targets_for_call_site.size());
                    // A hint of 127 is interpreted as "always optimize" so we assign it to
                    // infinity.
                    // A hint of 0 has already been handled as "never optimize".
                    // For the range 1-64, the formula for the hint is
                    // f = log_2(n/N) + 32, where (n/N) is the relative call count for this
                    // function offset. Therefore (n/N) = 2^(f - 32).
                    let relative_call_count_for_offset: f64 =
                        if frequency == 127 { f64::INFINITY } else { pow_value_i32(2, frequency as i32 - 32) };
                    let mut i: usize = 0;
                    while i < function_calls.size() {
                        'next2: {
                            let relative_call_count_for_call =
                                call_targets_for_call_site.index_mut(i).call_frequency_percent as f64 / 100.0
                                    * relative_call_count_for_offset;
                            let callee_index = call_targets_for_call_site.index_mut(i).function_index;
                            if callee_index < self.data.module.num_imported_functions
                                || callee_index as usize >= self.data.module.functions.size()
                            {
                                has_non_inlineable_targets = true;
                            }
                            if callee_index as usize >= self.data.module.functions.size() {
                                // The hint is out-of-bounds.
                                *function_calls.index(i).m() = Ptr::null();
                                break 'next2;
                            }
                            let code_length: u32 = if (callee_index as usize) < self.data.module.functions.size() {
                                self.data.module.functions.index(callee_index as usize).code.length()
                            } else {
                                0
                            };
                            // Propagate relative call counts into the nested InliningTree.
                            // TODO(manoskouk): This will propagate infinity to all the subcalls
                            // too, is this something we want?
                            *function_calls.index(i).m() = self.data.zone.make_inlining_tree(
                                self.data,
                                callee_index,
                                relative_call_count_for_call * self.relative_call_count,
                                code_length as i32,
                                self.function_index,
                                instruction_frequencies_index,
                                i as i32,
                                self.depth.wrapping_add(1),
                            );
                        }
                        i += 1;
                    }
                    self.function_calls_map.emplace_ref(offset.p(), function_calls.p());
                    self.has_non_inlineable_targets_map.emplace_ref(offset.p(), has_non_inlineable_targets.p());
                }
                begin.inc();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeNodeOrdering {
    pub _empty: u8,
}

impl TreeNodeOrdering {
    #[inline]
    pub unsafe fn call(&self, t1: Ptr<InliningTree>, t2: Ptr<InliningTree>) -> bool {
        // Prefer callees with a higher score, and if the scores are equal,
        // those with a lower function index (to make the queue ordering strict).
        lt(
            cmp_f64(
                make_pair::<f64, u32, _, _, _, _>(t1.score(), t2.function_index()),
                make_pair::<f64, u32, _, _, _, _>(t2.score(), t1.function_index()),
            ),
            CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl InliningTree {
    /// Recursively expand the tree by expanding this node and children nodes etc.
    /// Nodes are prioritized by their `score`. Expansion continues until
    /// `MAX_INLINED_COUNT` nodes are expanded or `budget` (in wire-bytes size) is
    /// depleted.
    pub unsafe fn fully_expand(&self) {
        rt::dcheck!(self.function_index == self.data.topmost_caller_index);
        let initial_wire_byte_size =
            self.data.module.functions.index(self.function_index as usize).code.length() as usize;
        let mut inlined_wire_byte_count: usize = 0;
        rt::scoped!(PriorityQueueInliningTree, queue = PriorityQueueInliningTree::new());
        queue.push_move(self.p());
        let mut inlined_count: i32 = 0;
        let _mutex_guard = rt::scoped(MutexGuard::new(self.data.module.type_feedback.mutex.p()));
        let feedback_map = self.data.module.type_feedback.feedback_for_function.p();
        let it = feedback_map.find_mut_3(self.function_index.p());
        if !eq(it, feedback_map.end_mut()) {
            self.data.m().work_per_invocation =
                it.second.num_executed_bytes as f64 / it.second.num_invocations.max(1) as f64;
        }
        while !queue.empty() && inlined_count < Self::MAX_INLINED_COUNT {
            let top = *queue.top();
            if V8_FLAGS.trace_wasm_inlining.to_value() {
                if top != self.p() {
                    printf(c"[function %d: in function %d, considering call #%d, case #%d, to function %d (relative_call_count=%lf, size=%d, score=%lf)... ".p(), rt::va!(self.data.topmost_caller_index, top.caller_index, top.feedback_slot, top.case, top.function_index as i32, top.relative_call_count, top.wire_byte_size, top.score()));
                } else {
                    printf(c"[function %d: expanding topmost caller... ".p(), rt::va!(self.data.topmost_caller_index));
                }
            }
            queue.pop();
            // DCHECK_LT(top->function_index, data->module->functions.size());
            if top.function_index < self.data.module.num_imported_functions {
                if V8_FLAGS.trace_wasm_inlining.to_value() && top != self.p() {
                    printf(c"imported function]\n".p(), rt::va!());
                }
                continue;
            }
            // Key idea: inlining hot calls is good, inlining big functions is bad,
            // so inline when a candidate is "hotter than it is big". Exception:
            // tiny candidates can get inlined regardless of their call count.
            if top.wire_byte_size >= 12 && !V8_FLAGS.wasm_inlining_ignore_call_counts.to_value() {
                rt::dcheck!(top != self.p());
                if !top.hot_enough_to_inline(initial_wire_byte_size, inlined_wire_byte_count) {
                    if V8_FLAGS.trace_wasm_inlining.to_value() {
                        printf(c"not called often enough]\n".p(), rt::va!());
                    }
                    continue;
                }
            }
            if top != self.p() && !top.small_enough_to_inline(initial_wire_byte_size, inlined_wire_byte_count) {
                if V8_FLAGS.trace_wasm_inlining.to_value() {
                    printf(c"not enough inlining budget]\n".p(), rt::va!());
                }
                continue;
            }
            if V8_FLAGS.trace_wasm_inlining.to_value() && top != self.p() {
                printf(c"decided to inline! ".p(), rt::va!());
            }
            top.inline();
            inlined_count += 1;
            // For tiny functions, inlining may actually decrease generated code size
            // because we have one less call and don't need to push arguments, etc.
            // Subtract a little bit from the code size increase, such that inlining
            // these tiny functions doesn't use up any of the budget.
            let one_less_call: i32 = 6; // Guesstimated savings per call.
            inlined_wire_byte_count =
                inlined_wire_byte_count.wrapping_add(top.wire_byte_size.wrapping_sub(one_less_call).max(0) as usize);
            if !top.feedback_found() {
                if V8_FLAGS.trace_wasm_inlining.to_value() {
                    printf(c"no feedback yet or no callees]\n".p(), rt::va!());
                }
            } else if top.depth < Self::MAX_INLINING_NESTING_DEPTH {
                if V8_FLAGS.trace_wasm_inlining.to_value() {
                    printf(
                        c"queueing %zu callee(s)]\n".p(),
                        rt::va!(if matches!(top.mode(), InliningTreeMode::Vector) {
                            top.function_calls.size()
                        } else {
                            top.function_calls_map.size()
                        }),
                    );
                }
                if matches!(top.mode(), InliningTreeMode::Vector) {
                    for cases in rt::values(top.function_calls.begin(), top.function_calls.end()) {
                        for call in rt::values(cases.begin(), cases.end()) {
                            if !call.is_null() {
                                queue.push(call);
                            }
                        }
                    }
                } else {
                    rt::dcheck!(matches!(top.mode(), InliningTreeMode::Map));
                    let begin = top.function_calls_map.begin_mut();
                    let end = top.function_calls_map.end_mut();
                    while ne(begin, end) {
                        let cases = begin.deref().second;
                        for call in rt::values(cases.begin(), cases.end()) {
                            if !call.is_null() {
                                queue.push(call);
                            }
                        }
                        begin.inc();
                    }
                }
            } else if V8_FLAGS.trace_wasm_inlining.to_value() {
                printf(c"max inlining depth reached]\n".p(), rt::va!());
            }
        }
        if V8_FLAGS.trace_wasm_inlining.to_value() && !queue.empty() {
            printf(
                c"[function %d: too many inlining candidates, stopping...]\n".p(),
                rt::va!(self.data.topmost_caller_index),
            );
        }
    }

    /// Returns true if the current candidate is called often enough to make up for
    /// its size.
    pub unsafe fn hot_enough_to_inline(&self, initial_wire_byte_size: usize, inlined_wire_byte_count: usize) -> bool {
        // A call that happens a thousand times per invocation of the caller is still
        // cold if the caller executes a million other instructions meanwhile, like
        // the main loop of an interpreter does. And a call that happens at every
        // third invocation is hot if the caller does little else. So what counts is
        // how much code the caller executes per call: the less, the larger is the
        // part of its time that inlining can save.
        // Without this information, assume a short-running caller.
        let default_work_per_invocation: f64 = 6e02;
        let work_per_invocation: f64 = if self.data.work_per_invocation > 0.0 {
            self.data.work_per_invocation
        } else {
            default_work_per_invocation
        };
        // The time saved grows with the number of calls, and the time for optimizing
        // the caller grows with the size of the callee. So the larger the callee, the
        // less code may the caller execute per call: e.g., at most 60 kB (of Liftoff
        // code) if the callee has 100 wire bytes.
        let max_work_per_call_times_size: f64 = 6e06;
        // Large functions have costs of their own: they get optimized later, need
        // more registers, and copies of the same callee in many callers compete for
        // the instruction cache. So once a function has doubled its size, calls must
        // be the hotter the more it grows. Small functions may grow a little more.
        let free_growth: f64 = 1e03;
        let growth = inlined_wire_byte_count as f64 / (initial_wire_byte_size as f64 + free_growth);
        self.score() * max_work_per_call_times_size >= work_per_invocation * rt::max(1.0f64, growth)
    }

    /// Returns true if there is still enough budget left to inline the current
    /// candidate given the initial graph size and the already inlined wire bytes.
    pub unsafe fn small_enough_to_inline(
        &self,
        initial_wire_byte_size: usize,
        mut inlined_wire_byte_count: usize,
    ) -> bool {
        if self.wire_byte_size > V8_FLAGS.wasm_inlining_max_size.to_value() as i32 {
            return false;
        }
        // For tiny functions, let's be a bit more generous.
        // TODO(dlehmann): Since we don't use up budget (i.e., increase
        // `inlined_wire_byte_count` see above) for very tiny functions, we might be
        // able to remove/simplify this code in the future.
        if self.wire_byte_size < 12 {
            if inlined_wire_byte_count > 100 {
                inlined_wire_byte_count -= 100;
            } else {
                inlined_wire_byte_count = 0;
            }
        }
        // For small-ish functions, the inlining budget is defined by the larger of
        // 1) the wasm_inlining_min_budget and
        // 2) the max_growth_factor * initial_wire_byte_size.
        // Inlining a little bit should always be fine even for tiny functions (1),
        // otherwise (2) makes sure that the budget scales in relation with the
        // original function size, to limit the compile time increase caused by
        // inlining.
        let mut budget_small_function = V8_FLAGS
            .wasm_inlining_min_budget
            .to_value()
            .max(rt::f64_to_usize(self.data.max_growth_factor * initial_wire_byte_size as f64));
        // For large functions, growing by the same factor would add too much
        // compilation effort, so we also apply a fixed cap. However, independent
        // of the budget cap, for large functions we should still allow a little
        // inlining, which is why we allow 10% of the graph size is the minimal
        // budget even for large functions that exceed the regular budget.
        //
        // Note for future tuning: it might make sense to allow 20% here, and in
        // turn perhaps lower --wasm-inlining-budget. The drawback is that this
        // would allow truly huge functions to grow even bigger; the benefit is
        // that we wouldn't fall off as steep a cliff when hitting the cap.
        let mut budget_large_function = self.data.budget_cap.max(rt::f64_to_usize(initial_wire_byte_size as f64 * 1.1));
        if self.data.work_per_invocation > 0.0 {
            // {hot_enough_to_inline} has weighed the benefit against the growth already,
            // so only limit the size of the result.
            budget_large_function =
                self.data.budget_cap_for_hot_calls.max(rt::f64_to_usize(initial_wire_byte_size as f64 * 1.1));
            budget_small_function = budget_large_function;
        }
        let total_size =
            initial_wire_byte_size.wrapping_add(inlined_wire_byte_count).wrapping_add(self.wire_byte_size as usize);
        if V8_FLAGS.trace_wasm_inlining.to_value() {
            printf(
                c"budget=min(%zu, %zu), size %zu->%zu ".p(),
                rt::va!(
                    budget_small_function,
                    budget_large_function,
                    initial_wire_byte_size.wrapping_add(inlined_wire_byte_count),
                    total_size
                ),
            );
        }
        total_size < budget_small_function.min(budget_large_function)
    }
}
