// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/inlining-tree.h

use crate::lib::atomic::AtomicBasePerThreadSynchState;
use crate::lib::compare::{CmpUnspecifiedParam, lt};
use crate::lib::iterator::{WrapIterU32PairPtr_3, __wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapBoolU32, MapInliningTree, MapU32PairVectorCallTargetVector, MapU32PairVectorU8, __map_const_iterator,
    __map_iterator, eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::queue::PriorityQueueInliningTree;
use crate::lib::tree::{
    TreeConstIteratorU32ValueTypeU32PairVectorCallTargetVector, TreeConstIteratorU32ValueTypeU32PairVectorU8,
    TreeIteratorInliningTree, TreeNodeU32PairVectorCallTargetVector, TreeNodeU32PairVectorU8, __tree_node,
};
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, eq};
use crate::lib::utility::{PairU32ConstInliningTree, make_pair, pair};
use crate::lib::vector::{VectorU32PairAllocatorCallTargetVector, VectorU32PairAllocatorU8, VectorWasmFunction};
use crate::opaque::ValueTypeInliningTree;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::copies::lib::math::pow_x_i32;
use crate::src::copies::lib::utility::cmp_f64;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorageVtable};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::wasm_module::{CallSiteFeedback, CallTarget, FunctionTypeFeedback, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CALL_REF, EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT,
    EXPR_RETURN_CALL_REF, WasmOpcode,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapInliningTree, ZoneMapLess};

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
    pub data: *mut InliningTreeData,
    pub mode: InliningTreeMode,
    pub function_index: u32,
    pub relative_call_count: f64,
    pub wire_byte_size: i32,
    pub is_inlined: bool,
    pub feedback_found: bool,
    pub function_calls: Vector<Vector<*mut InliningTree>>,
    pub function_calls_map: ZoneMapInliningTree,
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
    pub zone: *mut Zone,
    pub module: *const WasmModule,
    pub wire_bytes: *const WireBytesStorage,
    pub max_growth_factor: f64,
    pub budget_cap: usize,
    pub topmost_caller_index: u32,
}

impl InliningTreeData {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        module: *const WasmModule,
        wire_bytes: *const WireBytesStorage,
        topmost_caller_index: u32,
    ) -> Self {
        let mut this = Self { zone, module, wire_bytes, max_growth_factor: 0.0, budget_cap: 0, topmost_caller_index };
        let scaled = InliningTree::budget_scale_factor(module);
        // We found experimentally that we need to allow a larger growth factor
        // for Turboshaft to achieve similar inlining decisions as in Turbofan;
        // presumably because some functions that have a small wire size of their
        // own still need to be allowed to inline some callees.
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let turboshaft_adjustment: i32 = 2;
        let high_growth = ((*V8_FLAGS.p()).wasm_inlining_factor.to_usize() as i32).wrapping_add(turboshaft_adjustment);
        // A value of 1 would be equivalent to disabling inlining entirely.
        let lowest_useful_value: i32 = 2;
        let low_growth = lowest_useful_value.max(high_growth.wrapping_sub(3));
        this.max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        // The {wasm_inlining_budget} value has been tuned for Turbofan node
        // counts. Turboshaft looks at wire bytes instead, and on average there
        // are about 0.74 TF nodes per wire byte, so we apply a small factor to
        // account for the difference, so we get similar inlining decisions in
        // both compilers.
        // TODO(jkummerow): When TF is gone, remove this factor by folding it
        // into the flag's default value.
        let turboshaft_correction_factor: f64 = 1.2;
        let high_cap = (*V8_FLAGS.p()).wasm_inlining_budget.to_usize() as f64 * turboshaft_correction_factor;
        let low_cap = high_cap / 1e01;
        this.budget_cap = rt::f64_to_usize(low_cap * (1.0 - scaled) + high_cap * scaled);
        this
    }
}

impl InliningTree {
    #[inline]
    pub unsafe fn create_root(
        zone: *mut Zone,
        module: *const WasmModule,
        wire_bytes: *const WireBytesStorage,
        function_index: u32,
    ) -> *mut Self {
        // Relative call count
        // Wire byte size. `0` causes the root node to always get
        // expanded, regardless of budget.
        // Caller, feedback slot, case.
        // Inlining depth.
        let tree = Zone::make_inlining_tree(
            zone,
            Zone::make::<InliningTreeData>(zone, InliningTreeData::new(zone, module, wire_bytes, function_index)),
            function_index,
            1.0,
            0,
            u32::MAX,
            -1,
            -1,
            0,
        );
        Self::fully_expand(tree);
        tree
    }

    /// This should stay roughly in sync with the full logic below, but not rely
    /// on having observed any call counts. Since it therefore can't simulate
    /// regular behavior accurately anyway, it may be a very coarse approximation.
    #[inline]
    pub unsafe fn no_liftoff_budget(module: *const WasmModule, func_index: u32) -> i32 {
        let wirebytes = (*VectorWasmFunction::index_const(&raw const (*module).functions, func_index as usize))
            .code
            .length() as usize;
        let scaled = Self::budget_scale_factor(module);
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let turboshaft_adjustment: i32 = 2;
        let high_growth = ((*V8_FLAGS.p()).wasm_inlining_factor.to_usize() as i32).wrapping_add(turboshaft_adjustment);
        let lowest_useful_value: i32 = 2;
        let low_growth = lowest_useful_value.max(high_growth.wrapping_sub(3));
        let max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        ((*V8_FLAGS.p()).wasm_inlining_min_budget.to_usize() as i32)
            .max(rt::f64_to_i32(max_growth_factor * wirebytes as f64))
    }

    #[inline]
    pub unsafe fn score(this: *const Self) -> f64 {
        // '0' can only happen for imported functions. Every valid declared
        // function has to have size at least 2 (locals count, EXPR_END).
        if (*this).wire_byte_size == 0 { 0.0 } else { (*this).relative_call_count / (*this).wire_byte_size as f64 }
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
    pub unsafe fn function_calls(this: *mut Self) -> Vector<Vector<*mut Self>> { (*this).function_calls }

    #[inline]
    pub unsafe fn function_calls_map(this: *mut Self) -> *mut ZoneMapInliningTree {
        &raw mut (*this).function_calls_map
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(this: *mut Self) -> Vector<bool> { (*this).has_non_inlineable_targets }

    #[inline]
    pub unsafe fn has_non_inlineable_targets_map(this: *mut Self) -> *mut ZoneMapLess<u32, bool> {
        &raw mut (*this).has_non_inlineable_targets_map
    }

    #[inline]
    pub unsafe fn feedback_found(this: *mut Self) -> bool { (*this).feedback_found }

    #[inline]
    pub unsafe fn is_inlined(this: *mut Self) -> bool { (*this).is_inlined }

    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 { (*this).function_index }

    #[inline]
    pub unsafe fn mode(this: *mut Self) -> InliningTreeMode { (*this).mode }

    #[inline]
    pub unsafe fn budget_scale_factor(module: *const WasmModule) -> f64 {
        // If there are few small functions, that indicates that the toolchain
        // already performed significant inlining, so we reduce the budget
        // significantly as further inlining has diminishing benefits.
        // For both major knobs, we apply a smoothened step function based on
        // the module's percentage of small functions (sfp):
        //   sfp <= 25%: use "low" budget
        //   sfp >= 50%: use "high" budget
        //   25% < sfp < 50%: interpolate linearly between both budgets.
        let small_function_percentage =
            AtomicBasePerThreadSynchState::to_u32(&raw const (*module).num_small_functions.base.base) as f64 * 100.0
                / (*module).num_declared_functions as f64;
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
        this: *mut Self,
        shared: *mut InliningTreeData,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) {
        (*this).data = shared;
        (*this).mode = InliningTreeMode::Uninitialized;
        (*this).function_index = function_index;
        (*this).relative_call_count = relative_call_count;
        (*this).wire_byte_size = wire_byte_size;
        (*this).is_inlined = false;
        (*this).feedback_found = false;
        (*this).function_calls = Vector::<Vector<*mut Self>>::new();
        ZoneMapInliningTree::construct(&raw mut (*this).function_calls_map, (*shared).zone);
        (*this).has_non_inlineable_targets = Vector::<bool>::new();
        ZoneMapLess::<u32, bool>::construct(&raw mut (*this).has_non_inlineable_targets_map, (*shared).zone);
        (*this).depth = depth;
        (*this).caller_index = caller_index;
        (*this).feedback_slot = feedback_slot;
        (*this).case = the_case;
    }

    /// Mark this function call as inline and initialize `function_calls` based
    /// on the `module->type_feedback`.
    pub unsafe fn inline(this: *mut Self) {
        (*this).is_inlined = true;
        let feedback_map = &raw mut (*((*(*this).data).module as *mut WasmModule)).type_feedback.feedback_for_function;
        let feedback_it = UnorderedMapFunctionTypeFeedback::find_u32(feedback_map, &raw const (*this).function_index);
        if !eq::<u32, FunctionTypeFeedback>(feedback_it, UnorderedMapFunctionTypeFeedback::end(feedback_map)) {
            // Feedback found. Populate the `function_calls` vector with child nodes.
            let feedback = &raw const (*feedback_it.arrow()).second;
            let type_feedback = Vector::<CallSiteFeedback>::from_span(<UniqueArray<CallSiteFeedback>>::as_span(
                &raw const (*feedback).feedback_vector,
            ));
            if !type_feedback.empty() {
                (*this).feedback_found = true;
                (*this).mode = InliningTreeMode::Vector;
                (*this).function_calls =
                    Zone::allocate_vector::<Vector<*mut Self>>((*(*this).data).zone, type_feedback.size());
                (*this).has_non_inlineable_targets =
                    Zone::allocate_vector_2::<bool>((*(*this).data).zone, type_feedback.size());
                for i in 0..type_feedback.size() {
                    *(*this).function_calls.index(i) = Zone::allocate_vector::<*mut Self>(
                        (*(*this).data).zone,
                        CallSiteFeedback::num_cases(type_feedback.index(i)) as usize,
                    );
                    *(*this).has_non_inlineable_targets.index(i) =
                        CallSiteFeedback::has_non_inlineable_targets(type_feedback.index(i));
                    let mut the_case: i32 = 0;
                    while the_case < CallSiteFeedback::num_cases(type_feedback.index(i)) {
                        let callee_index = CallSiteFeedback::function_index(type_feedback.index(i), the_case) as u32;
                        let relative_call_count: f64 = if (*feedback).num_invocations != 0 {
                            CallSiteFeedback::call_count(type_feedback.index(i), the_case) as f64
                                / (*feedback).num_invocations as f64
                        } else {
                            0.0
                        };
                        // Propagate relative call counts into the nested InliningTree.
                        *(*(*this).function_calls.index(i)).index(the_case as usize) = Zone::make_inlining_tree(
                            (*(*this).data).zone,
                            (*this).data,
                            callee_index,
                            relative_call_count * (*this).relative_call_count,
                            (*VectorWasmFunction::index_const(
                                &raw const (*(*(*this).data).module).functions,
                                callee_index as usize,
                            ))
                            .code
                            .length() as i32,
                            (*this).function_index,
                            i as i32,
                            the_case,
                            (*this).depth.wrapping_add(1),
                        );
                        the_case += 1;
                    }
                }
                return;
            }
        }
        // No feedback found. If the feature is enabled, populate
        // `function_calls_map` based on compilation hints.
        if (*V8_FLAGS.p()).wasm_compilation_hints.to_bool() {
            let instruction_frequencies_it = MapU32PairVectorU8::find_const(
                &raw const (*(*(*this).data).module).instruction_frequencies,
                &raw const (*this).function_index,
            );
            if eq_tree_const_iterator::<u32, VectorU32PairAllocatorU8, TreeNodeU32PairVectorU8>(
                instruction_frequencies_it,
                MapU32PairVectorU8::end_const(&raw const (*(*(*this).data).module).instruction_frequencies),
            ) {
                return;
            }
            let instruction_frequencies = &raw const (*__map_const_iterator::<
                TreeConstIteratorU32ValueTypeU32PairVectorU8,
            >::arrow(&raw const instruction_frequencies_it))
            .second;
            let mut call_targets: *const VectorU32PairAllocatorCallTargetVector =
                std::ptr::null::<VectorU32PairAllocatorCallTargetVector>();
            let call_targets_it = MapU32PairVectorCallTargetVector::find_const(
                &raw const (*(*(*this).data).module).call_targets,
                &raw const (*this).function_index,
            );
            if ne_tree_const_iterator::<
                u32,
                VectorU32PairAllocatorCallTargetVector,
                TreeNodeU32PairVectorCallTargetVector,
            >(
                call_targets_it,
                MapU32PairVectorCallTargetVector::end_const(&raw const (*(*(*this).data).module).call_targets),
            ) {
                call_targets = &raw const (*__map_const_iterator::<
                    TreeConstIteratorU32ValueTypeU32PairVectorCallTargetVector,
                >::arrow(&raw const call_targets_it))
                .second;
            }
            (*this).feedback_found = true;
            (*this).mode = InliningTreeMode::Map;
            let wire_bytes: ConstVector<u8> =
                ((**((*(*this).data).wire_bytes as *const *const WireBytesStorageVtable)).get_code)(
                    (*(*this).data).wire_bytes,
                    rt::same_bytes(
                        (*VectorWasmFunction::index_const(
                            &raw const (*(*(*this).data).module).functions,
                            (*this).function_index as usize,
                        ))
                        .code,
                    ),
                );
            rt::object!(decoder = Decoder::construct(wire_bytes, 0));
            let mut call_targets_index: usize = 0;
            let mut instruction_frequencies_index: i32 = -1;
            let mut begin = VectorU32PairAllocatorU8::begin_const(instruction_frequencies);
            let end = VectorU32PairAllocatorU8::end_const(instruction_frequencies);
            'outer: while !eq_wrap_iter_wrap_iter::<pair<u32, u8>>(begin, end) {
                'next: {
                    let pair { first: mut offset, second: frequency } = *begin.deref();
                    instruction_frequencies_index = instruction_frequencies_index.wrapping_add(1);
                    if frequency == 0 {
                        // "Never optimize" hint.
                        break 'next;
                    }
                    rt::object!(SmallVector<CallTarget, 4>, call_targets_for_call_site = <SmallVector<CallTarget, 4>>::construct_5());
                    Decoder::consume_bytes(decoder, offset.wrapping_sub(Decoder::pc_offset(decoder)), c"skip".as_ptr());
                    // Break if {offset} points past the end of the function.
                    if !Decoder::more(decoder) {
                        if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                            print_f(
                                c"(function %d: instruction-hint offset %d OOB, ignoring the rest)\n".as_ptr(),
                                rt::va!((*this).function_index, offset),
                            );
                        }
                        break 'outer;
                    }
                    match Decoder::consume_u8(decoder, c"uint8_t".as_ptr()) as WasmOpcode {
                        EXPR_CALL_FUNCTION | EXPR_RETURN_CALL => 'switch: {
                            // For direct calls, find the call target in the wire bytes.
                            let mut function_index = Decoder::consume_u32v(decoder, c"function index".as_ptr());
                            if Decoder::failed(decoder) {
                                if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                    print_f(
                                        c"(function %d: reached end of function, ignoring the rest of the hints)"
                                            .as_ptr(),
                                        rt::va!((*this).function_index),
                                    );
                                }
                                break 'switch;
                            }
                            if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                print_f(
                                    c"(function %d: found direct call to %d at offset %d)\n".as_ptr(),
                                    rt::va!((*this).function_index, function_index, offset),
                                );
                            }
                            <SmallVector<CallTarget, 4>>::emplace_back_3::<*mut u32, u32, u32>(
                                call_targets_for_call_site,
                                &raw mut function_index,
                                &mut 100,
                            );
                        }
                        EXPR_CALL_INDIRECT
                        | EXPR_RETURN_CALL_INDIRECT
                        | EXPR_CALL_REF
                        | EXPR_RETURN_CALL_REF => 'switch: {
                            if call_targets.is_null() {
                                if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                    print_f(
                                        c"(function %d: no call targets, skipping instruction frequencies)\n".as_ptr(),
                                        rt::va!((*this).function_index),
                                    );
                                }
                                // No call targets, do not inline.
                                break 'switch;
                            }
                            // Find the call targets vector that corresponds to this offset.
                            // Both call_targets and instruction_frequencies are ordered by
                            // offset.
                            while call_targets_index < VectorU32PairAllocatorCallTargetVector::size(call_targets)
                                && (*VectorU32PairAllocatorCallTargetVector::index_const(
                                    call_targets,
                                    call_targets_index,
                                ))
                                .first
                                    < offset
                            {
                                if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                    print_f(c"(function %d: no instruction frequencies or direct call at offset %d, skipping call targets)\n".as_ptr(), rt::va!((*this).function_index, offset));
                                }
                                call_targets_index += 1;
                            }
                            // Did not find call targets.
                            if call_targets_index >= VectorU32PairAllocatorCallTargetVector::size(call_targets)
                                || (*VectorU32PairAllocatorCallTargetVector::index_const(
                                    call_targets,
                                    call_targets_index,
                                ))
                                .first
                                    != offset
                            {
                                if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                    print_f(c"(function %d: no call targets at offset %d, skipping instruction frequencies)\n".as_ptr(), rt::va!((*this).function_index, offset));
                                }
                                break 'switch;
                            }
                            if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                print_f(
                                    c"(function %d: found indirect call at offset %d)\n".as_ptr(),
                                    rt::va!((*this).function_index, offset),
                                );
                            }
                            <SmallVector<CallTarget, 4>>::assign(
                                call_targets_for_call_site,
                                &raw const (*VectorU32PairAllocatorCallTargetVector::index_const(
                                    call_targets,
                                    call_targets_index,
                                ))
                                .second,
                            );
                        }
                        _ => {
                            if (*V8_FLAGS.p()).trace_wasm_compilation_hints.to_bool() {
                                print_f(
                                    c"(function %d: hint at offset %d does not map to a call instruction, ignoring)\n"
                                        .as_ptr(),
                                    rt::va!((*this).function_index, offset),
                                );
                            }
                        }
                    }
                    if Decoder::failed(decoder) {
                        break 'outer;
                    }
                    if <SmallVector<CallTarget, 4>>::empty(call_targets_for_call_site) {
                        break 'next;
                    }
                    let mut has_non_inlineable_targets = false;
                    let mut function_calls = Zone::allocate_vector::<*mut Self>(
                        (*(*this).data).zone,
                        <SmallVector<CallTarget, 4>>::size(call_targets_for_call_site),
                    );
                    // A hint of 127 is interpreted as "always optimize" so we assign it to
                    // infinity.
                    // A hint of 0 has already been handled as "never optimize".
                    // For the range 1-64, the formula for the hint is
                    // f = log_2(n/N) + 32, where (n/N) is the relative call count for this
                    // function offset. Therefore (n/N) = 2^(f - 32).
                    let relative_call_count_for_offset: f64 =
                        if frequency == 127 { f64::INFINITY } else { pow_x_i32(2, frequency as i32 - 32) };
                    let mut i: usize = 0;
                    while i < function_calls.size() {
                        'next2: {
                            let relative_call_count_for_call =
                                (*<SmallVector<CallTarget, 4>>::index(call_targets_for_call_site, i))
                                    .call_frequency_percent as f64
                                    / 100.0
                                    * relative_call_count_for_offset;
                            let callee_index =
                                (*<SmallVector<CallTarget, 4>>::index(call_targets_for_call_site, i)).function_index;
                            if callee_index < (*(*(*this).data).module).num_imported_functions
                                || callee_index as usize
                                    >= VectorWasmFunction::size(&raw const (*(*(*this).data).module).functions)
                            {
                                has_non_inlineable_targets = true;
                            }
                            if callee_index as usize
                                >= VectorWasmFunction::size(&raw const (*(*(*this).data).module).functions)
                            {
                                // The hint is out-of-bounds.
                                *function_calls.index(i) = std::ptr::null_mut::<Self>();
                                break 'next2;
                            }
                            let code_length: u32 = if (callee_index as usize)
                                < VectorWasmFunction::size(&raw const (*(*(*this).data).module).functions)
                            {
                                (*VectorWasmFunction::index_const(
                                    &raw const (*(*(*this).data).module).functions,
                                    callee_index as usize,
                                ))
                                .code
                                .length()
                            } else {
                                0
                            };
                            // Propagate relative call counts into the nested InliningTree.
                            // TODO(manoskouk): This will propagate infinity to all the subcalls
                            // too, is this something we want?
                            *function_calls.index(i) = Zone::make_inlining_tree(
                                (*(*this).data).zone,
                                (*this).data,
                                callee_index,
                                relative_call_count_for_call * (*this).relative_call_count,
                                code_length as i32,
                                (*this).function_index,
                                instruction_frequencies_index,
                                i as i32,
                                (*this).depth.wrapping_add(1),
                            );
                        }
                        i += 1;
                    }
                    MapInliningTree::emplace::<
                        *mut u32,
                        *mut Vector<*mut Self>,
                        *mut u32,
                        *mut Vector<*mut Self>,
                        (),
                        (),
                    >(
                        &raw mut (*this).function_calls_map.base, &raw mut offset, &raw mut function_calls
                    );
                    MapBoolU32::emplace::<*mut u32, *mut bool, *mut u32, *mut bool, (), ()>(
                        &raw mut (*this).has_non_inlineable_targets_map.base,
                        &raw mut offset,
                        &raw mut has_non_inlineable_targets,
                    );
                }
                WrapIterU32PairPtr_3::inc(&raw mut begin);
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
    pub unsafe fn call(this: *mut Self, t1: *mut InliningTree, t2: *mut InliningTree) -> bool {
        // Prefer callees with a higher score, and if the scores are equal,
        // those with a lower function index (to make the queue ordering strict).
        lt(
            cmp_f64(
                make_pair::<f64, u32>(InliningTree::score(t1), InliningTree::function_index(t2)),
                make_pair::<f64, u32>(InliningTree::score(t2), InliningTree::function_index(t1)),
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
    pub unsafe fn fully_expand(this: *mut Self) {
        let initial_wire_byte_size = (*VectorWasmFunction::index_const(
            &raw const (*(*(*this).data).module).functions,
            (*this).function_index as usize,
        ))
        .code
        .length() as usize;
        let mut inlined_wire_byte_count: usize = 0;
        rt::scoped!(PriorityQueueInliningTree, queue = PriorityQueueInliningTree::new());
        PriorityQueueInliningTree::push_move(&raw mut queue, this);
        let mut inlined_count: i32 = 0;
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*((*(*this).data).module as *mut WasmModule)).type_feedback.mutex,
        ));
        while !PriorityQueueInliningTree::empty(&raw const queue) && inlined_count < Self::MAX_INLINED_COUNT {
            let top = *PriorityQueueInliningTree::top(&raw const queue);
            if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                if top != this {
                    print_f(c"[function %d: in function %d, considering call #%d, case #%d, to function %d (relative_call_count=%lf, size=%d, score=%lf)... ".as_ptr(), rt::va!((*(*this).data).topmost_caller_index, (*top).caller_index, (*top).feedback_slot, (*top).case, (*top).function_index as i32, (*top).relative_call_count, (*top).wire_byte_size, Self::score(top)));
                } else {
                    print_f(
                        c"[function %d: expanding topmost caller... ".as_ptr(),
                        rt::va!((*(*this).data).topmost_caller_index),
                    );
                }
            }
            PriorityQueueInliningTree::pop::<__wrap_iter<*mut *mut Self>>(&raw mut queue);
            if (*top).function_index < (*(*(*this).data).module).num_imported_functions {
                if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() && top != this {
                    print_f(c"imported function]\n".as_ptr(), rt::va!());
                }
                continue;
            }
            // Key idea: inlining hot calls is good, inlining big functions is bad,
            // so inline when a candidate is "hotter than it is big". Exception:
            // tiny candidates can get inlined regardless of their call count.
            if (*top).wire_byte_size >= 12 && !(*V8_FLAGS.p()).wasm_inlining_ignore_call_counts.to_bool() {
                if Self::score(top) < 0.0001 {
                    if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                        print_f(c"not called often enough]\n".as_ptr(), rt::va!());
                    }
                    continue;
                }
            }
            if top != this && !Self::small_enough_to_inline(top, initial_wire_byte_size, inlined_wire_byte_count) {
                if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                    print_f(c"not enough inlining budget]\n".as_ptr(), rt::va!());
                }
                continue;
            }
            if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() && top != this {
                print_f(c"decided to inline! ".as_ptr(), rt::va!());
            }
            Self::inline(top);
            inlined_count += 1;
            // For tiny functions, inlining may actually decrease generated code size
            // because we have one less call and don't need to push arguments, etc.
            // Subtract a little bit from the code size increase, such that inlining
            // these tiny functions doesn't use up any of the budget.
            let one_less_call: i32 = 6; // Guesstimated savings per call.
            inlined_wire_byte_count =
                inlined_wire_byte_count.wrapping_add((*top).wire_byte_size.wrapping_sub(one_less_call).max(0) as usize);
            if !Self::feedback_found(top) {
                if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                    print_f(c"no feedback yet or no callees]\n".as_ptr(), rt::va!());
                }
            } else if (*top).depth < Self::MAX_INLINING_NESTING_DEPTH {
                if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                    print_f(
                        c"queueing %zu callee(s)]\n".as_ptr(),
                        rt::va!(if matches!(Self::mode(top), InliningTreeMode::Vector) {
                            (*top).function_calls.size()
                        } else {
                            MapInliningTree::size(&raw const (*top).function_calls_map.base)
                        }),
                    );
                }
                if matches!(Self::mode(top), InliningTreeMode::Vector) {
                    for cases in rt::values((*top).function_calls.begin(), (*top).function_calls.end()) {
                        for call in rt::values(cases.begin(), cases.end()) {
                            if !call.is_null() {
                                PriorityQueueInliningTree::push(&raw mut queue, call);
                            }
                        }
                    }
                } else {
                    let mut begin = MapInliningTree::begin(&raw mut (*top).function_calls_map.base);
                    let end = MapInliningTree::end(&raw mut (*top).function_calls_map.base);
                    while ne::<u32, Vector<*mut Self>, __tree_node<ValueTypeInliningTree, PairU32ConstInliningTree>>(
                        begin, end,
                    ) {
                        let cases = (*__map_iterator::<TreeIteratorInliningTree>::deref(&raw const begin)).second;
                        for call in rt::values(cases.begin(), cases.end()) {
                            if !call.is_null() {
                                PriorityQueueInliningTree::push(&raw mut queue, call);
                            }
                        }
                        __map_iterator::<TreeIteratorInliningTree>::inc(&raw mut begin);
                    }
                }
            } else if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
                print_f(c"max inlining depth reached]\n".as_ptr(), rt::va!());
            }
        }
        if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() && !PriorityQueueInliningTree::empty(&raw const queue) {
            print_f(
                c"[function %d: too many inlining candidates, stopping...]\n".as_ptr(),
                rt::va!((*(*this).data).topmost_caller_index),
            );
        }
    }

    /// Returns true if there is still enough budget left to inline the current
    /// candidate given the initial graph size and the already inlined wire bytes.
    pub unsafe fn small_enough_to_inline(
        this: *mut Self,
        initial_wire_byte_size: usize,
        mut inlined_wire_byte_count: usize,
    ) -> bool {
        if (*this).wire_byte_size > (*V8_FLAGS.p()).wasm_inlining_max_size.to_usize() as i32 {
            return false;
        }
        // For tiny functions, let's be a bit more generous.
        // TODO(dlehmann): Since we don't use up budget (i.e., increase
        // `inlined_wire_byte_count` see above) for very tiny functions, we might be
        // able to remove/simplify this code in the future.
        if (*this).wire_byte_size < 12 {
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
        let budget_small_function = (*V8_FLAGS.p())
            .wasm_inlining_min_budget
            .to_usize()
            .max(rt::f64_to_usize((*(*this).data).max_growth_factor * initial_wire_byte_size as f64));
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
        let budget_large_function =
            (*(*this).data).budget_cap.max(rt::f64_to_usize(initial_wire_byte_size as f64 * 1.1));
        let total_size =
            initial_wire_byte_size.wrapping_add(inlined_wire_byte_count).wrapping_add((*this).wire_byte_size as usize);
        if (*V8_FLAGS.p()).trace_wasm_inlining.to_bool() {
            print_f(
                c"budget=min(%zu, %zu), size %zu->%zu ".as_ptr(),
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
