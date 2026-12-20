// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/inlining-tree.h

use crate::lib::__atomic::atomic::__atomic_base_ForceState_0;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_lt_partial_ordering};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter_const_pair_u32_u8_ptr};
use crate::lib::__math::exponential_functions::pow_i32_i32_0;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_5075, __tree_const_iterator_54ee, __tree_iterator_5dd4,
    __tree_node_0184, __tree_node_9f1a,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair, pair_const_u32_e47d,
};
use crate::lib::__vector::vector::{vector_WasmFunction, vector_pair_u32_CallTargetVector, vector_pair_u32_u8};
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_u32_4b6c, map_u32_8547, map_u32_bool_962b, map_u32_vector_pair_u32_u8,
};
use crate::lib::queue::priority_queue_InliningTree_ptr_6346;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_u32_FunctionTypeFeedback};
use crate::opaque::__value_type_u32_Vector_InliningTree_ptr;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::{CallTargetVector, base_kInlineSize_b0ac7};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::copies::lib::__utility::pair::op_cmp_f64_u32_f64_u32;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorage_vtable};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::wasm_module::{CallSiteFeedback, FunctionTypeFeedback, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprCallFunction, kExprCallIndirect, kExprCallRef, kExprReturnCall, kExprReturnCallIndirect,
    kExprReturnCallRef,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap_u32_Vector_InliningTree_ptr, internal_ZoneMap_10317};

/// Represents a tree of inlining decisions.
/// A node in the tree represents a function frame, and `function_calls_`
/// represent all direct/call_ref/call_indirect function calls in this frame.
/// Each element of `function_calls_` is itself a `Vector` of `InliningTree`s,
/// corresponding to the different speculative candidates for a
/// call_ref/call_indirect; for a direct call, it has a single element.
/// If a transitive element of `function_calls_` has its `is_inlined_` field set,
/// it should be inlined into the caller.
/// We have this additional datastructure for Turboshaft, since nodes in the
/// Turboshaft IR aren't easily expanded incrementally, so all the inlining
/// decisions are already made before graph building on this abstracted form of
/// the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTree {
    pub data_: *mut InliningTree_Data,
    pub mode_: InliningTree_Mode,
    pub function_index_: u32,
    pub relative_call_count_: f64,
    pub wire_byte_size_: i32,
    pub is_inlined_: bool,
    pub feedback_found_: bool,
    pub function_calls_: base_Vector_02473<base_Vector_02473<*mut InliningTree>>,
    pub function_calls_map_: ZoneMap_u32_Vector_InliningTree_ptr,
    pub has_non_inlineable_targets_: base_Vector_02473<bool>,
    pub has_non_inlineable_targets_map_: internal_ZoneMap_10317<u32, bool>,
    pub depth_: u32,
    /// For tracing.
    pub caller_index_: u32,
    pub feedback_slot_: i32,
    pub case_: i32,
}

pub type InliningTree_Mode = i32;
pub mod inlining_tree_mode {
    pub const kUninitialized: i32 = 0;
    pub const kVector: i32 = 1;
    pub const kMap: i32 = 2;
}

impl InliningTree {
    #[inline]
    pub unsafe fn CreateRoot(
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
        let tree = Zone::New_InliningTree(
            zone,
            Zone::internal_New_T_102_41a51::<InliningTree_Data>(
                zone,
                InliningTree_Data::new(zone, module, wire_bytes, function_index),
            ),
            function_index,
            1.0,
            0,
            u32::MAX,
            -1,
            -1,
            0,
        );
        Self::FullyExpand(tree);
        tree
    }

    /// This should stay roughly in sync with the full logic below, but not rely
    /// on having observed any call counts. Since it therefore can't simulate
    /// regular behavior accurately anyway, it may be a very coarse approximation.
    #[inline]
    pub unsafe fn NoLiftoffBudget(module: *const WasmModule, func_index: u32) -> i32 {
        let wirebytes = (*vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize))
            .code
            .length() as usize;
        let scaled = Self::BudgetScaleFactor(module);
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let kTurboshaftAdjustment: i32 = 2;
        let high_growth = ((*v8_flags.p()).wasm_inlining_factor.to_usize() as i32).wrapping_add(kTurboshaftAdjustment);
        let kLowestUsefulValue: i32 = 2;
        let low_growth = kLowestUsefulValue.max(high_growth.wrapping_sub(3));
        let max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        ((*v8_flags.p()).wasm_inlining_min_budget.to_usize() as i32)
            .max(rt::f64_to_i32(max_growth_factor * wirebytes as f64))
    }

    #[inline]
    pub unsafe fn score(this: *const Self) -> f64 {
        // '0' can only happen for imported functions. Every valid declared
        // function has to have size at least 2 (locals count, kExprEnd).
        if (*this).wire_byte_size_ == 0 { 0.0 } else { (*this).relative_call_count_ / (*this).wire_byte_size_ as f64 }
    }

    /// TODO(dlehmann,manoskouk): We are running into this limit, e.g., for the
    /// "argon2-wasm" benchmark.
    /// IIUC, this limit is in place because of the encoding of inlining IDs in
    /// a 6-bit bitfield in Turboshaft IR, which we should revisit.
    pub const kMaxInlinedCount: i32 = 60;

    /// Limit the nesting depth of inlining. Inlining decisions are based on call
    /// counts. A small function with high call counts that is called recursively
    /// would be inlined until all budget is used.
    /// TODO(14108): This still might not lead to ideal results. Other options
    /// could be explored like penalizing nested inlinees.
    pub const kMaxInliningNestingDepth: u32 = 7;

    #[inline]
    pub unsafe fn function_calls(this: *mut Self) -> base_Vector_02473<base_Vector_02473<*mut Self>> {
        (*this).function_calls_
    }

    #[inline]
    pub unsafe fn function_calls_map(this: *mut Self) -> *mut ZoneMap_u32_Vector_InliningTree_ptr {
        &raw mut (*this).function_calls_map_
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(this: *mut Self) -> base_Vector_02473<bool> {
        (*this).has_non_inlineable_targets_
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets_map(this: *mut Self) -> *mut internal_ZoneMap_10317<u32, bool> {
        &raw mut (*this).has_non_inlineable_targets_map_
    }

    #[inline]
    pub unsafe fn feedback_found(this: *mut Self) -> bool { (*this).feedback_found_ }

    #[inline]
    pub unsafe fn is_inlined(this: *mut Self) -> bool { (*this).is_inlined_ }

    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 { (*this).function_index_ }

    #[inline]
    pub unsafe fn mode(this: *mut Self) -> InliningTree_Mode { (*this).mode_ }

    #[inline]
    pub unsafe fn BudgetScaleFactor(module: *const WasmModule) -> f64 {
        // If there are few small functions, that indicates that the toolchain
        // already performed significant inlining, so we reduce the budget
        // significantly as further inlining has diminishing benefits.
        // For both major knobs, we apply a smoothened step function based on
        // the module's percentage of small functions (sfp):
        //   sfp <= 25%: use "low" budget
        //   sfp >= 50%: use "high" budget
        //   25% < sfp < 50%: interpolate linearly between both budgets.
        let small_function_percentage =
            __atomic_base_ForceState_0::to_u32(&raw const (*module).num_small_functions.base.base) as f64 * 100.0
                / (*module).num_declared_functions as f64;
        if small_function_percentage <= 25.0 {
            0.0
        } else if small_function_percentage >= 5e01 {
            1.0
        } else {
            (small_function_percentage - 25.0) / 25.0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTree_Data {
    pub zone: *mut Zone,
    pub module: *const WasmModule,
    pub wire_bytes: *const WireBytesStorage,
    pub max_growth_factor: f64,
    pub budget_cap: usize,
    pub topmost_caller_index: u32,
}

impl InliningTree_Data {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        module: *const WasmModule,
        wire_bytes: *const WireBytesStorage,
        topmost_caller_index: u32,
    ) -> Self {
        let mut this = Self { zone, module, wire_bytes, max_growth_factor: 0.0, budget_cap: 0, topmost_caller_index };
        let scaled = InliningTree::BudgetScaleFactor(module);
        // We found experimentally that we need to allow a larger growth factor
        // for Turboshaft to achieve similar inlining decisions as in Turbofan;
        // presumably because some functions that have a small wire size of their
        // own still need to be allowed to inline some callees.
        // TODO(jkummerow): When TF is gone, remove this adjustment by folding
        // it into the flag's default value.
        let kTurboshaftAdjustment: i32 = 2;
        let high_growth = ((*v8_flags.p()).wasm_inlining_factor.to_usize() as i32).wrapping_add(kTurboshaftAdjustment);
        // A value of 1 would be equivalent to disabling inlining entirely.
        let kLowestUsefulValue: i32 = 2;
        let low_growth = kLowestUsefulValue.max(high_growth.wrapping_sub(3));
        this.max_growth_factor = low_growth as f64 * (1.0 - scaled) + high_growth as f64 * scaled;
        // The {wasm_inlining_budget} value has been tuned for Turbofan node
        // counts. Turboshaft looks at wire bytes instead, and on average there
        // are about 0.74 TF nodes per wire byte, so we apply a small factor to
        // account for the difference, so we get similar inlining decisions in
        // both compilers.
        // TODO(jkummerow): When TF is gone, remove this factor by folding it
        // into the flag's default value.
        let kTurboshaftCorrectionFactor: f64 = 1.2;
        let high_cap = (*v8_flags.p()).wasm_inlining_budget.to_usize() as f64 * kTurboshaftCorrectionFactor;
        let low_cap = high_cap / 1e01;
        this.budget_cap = rt::f64_to_usize(low_cap * (1.0 - scaled) + high_cap * scaled);
        this
    }
}

impl InliningTree {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        shared: *mut InliningTree_Data,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) {
        (*this).data_ = shared;
        (*this).mode_ = inlining_tree_mode::kUninitialized;
        (*this).function_index_ = function_index;
        (*this).relative_call_count_ = relative_call_count;
        (*this).wire_byte_size_ = wire_byte_size;
        (*this).is_inlined_ = false;
        (*this).feedback_found_ = false;
        (*this).function_calls_ = base_Vector_02473::<base_Vector_02473<*mut Self>>::new();
        ZoneMap_u32_Vector_InliningTree_ptr::ctor(&raw mut (*this).function_calls_map_, (*shared).zone);
        (*this).has_non_inlineable_targets_ = base_Vector_02473::<bool>::new();
        internal_ZoneMap_10317::<u32, bool>::ctor(&raw mut (*this).has_non_inlineable_targets_map_, (*shared).zone);
        (*this).depth_ = depth;
        (*this).caller_index_ = caller_index;
        (*this).feedback_slot_ = feedback_slot;
        (*this).case_ = the_case;
    }

    /// Mark this function call as inline and initialize `function_calls_` based
    /// on the `module_->type_feedback`.
    pub unsafe fn Inline(this: *mut Self) {
        (*this).is_inlined_ = true;
        let feedback_map = &raw mut (*((*(*this).data_).module as *mut WasmModule)).type_feedback.feedback_for_function;
        let feedback_it = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(
            feedback_map,
            &raw const (*this).function_index_,
        );
        if !__Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
            feedback_it,
            unordered_map_u32_FunctionTypeFeedback::end(feedback_map),
        ) {
            // Feedback found. Populate the `function_calls_` vector with child nodes.
            let feedback = &raw const (*feedback_it.op_arrow()).second;
            let type_feedback = base_Vector_02473::<CallSiteFeedback>::new_T_59(UniqueArray::<
                CallSiteFeedback,
                *mut CallSiteFeedback,
            >::base_as_span_const_05b4d(
                &raw const (*feedback).feedback_vector,
            ));
            if !type_feedback.empty() {
                (*this).feedback_found_ = true;
                (*this).mode_ = inlining_tree_mode::kVector;
                (*this).function_calls_ =
                    Zone::AllocateVector::<base_Vector_02473<*mut Self>>((*(*this).data_).zone, type_feedback.size());
                (*this).has_non_inlineable_targets_ =
                    Zone::AllocateVector::<bool>((*(*this).data_).zone, type_feedback.size());
                for i in 0..type_feedback.size() {
                    *(*this).function_calls_.op_index(i) = Zone::AllocateVector::<*mut Self>(
                        (*(*this).data_).zone,
                        CallSiteFeedback::num_cases(type_feedback.op_index(i)) as usize,
                    );
                    *(*this).has_non_inlineable_targets_.op_index(i) =
                        CallSiteFeedback::has_non_inlineable_targets(type_feedback.op_index(i));
                    let mut the_case: i32 = 0;
                    while the_case < CallSiteFeedback::num_cases(type_feedback.op_index(i)) {
                        let callee_index = CallSiteFeedback::function_index(type_feedback.op_index(i), the_case) as u32;
                        let relative_call_count: f64 = if (*feedback).num_invocations != 0 {
                            CallSiteFeedback::call_count(type_feedback.op_index(i), the_case) as f64
                                / (*feedback).num_invocations as f64
                        } else {
                            0.0
                        };
                        // Propagate relative call counts into the nested InliningTree.
                        *(*(*this).function_calls_.op_index(i)).op_index(the_case as usize) = Zone::New_InliningTree(
                            (*(*this).data_).zone,
                            (*this).data_,
                            callee_index,
                            relative_call_count * (*this).relative_call_count_,
                            (*vector_WasmFunction::op_index_const(
                                &raw const (*(*(*this).data_).module).functions,
                                callee_index as usize,
                            ))
                            .code
                            .length() as i32,
                            (*this).function_index_,
                            i as i32,
                            the_case,
                            (*this).depth_.wrapping_add(1),
                        );
                        the_case = the_case.wrapping_add(1);
                    }
                }
                return;
            }
        }
        // No feedback found. If the feature is enabled, populate
        // `function_calls_map_` based on compilation hints.
        if (*v8_flags.p()).wasm_compilation_hints.to_bool() {
            let instruction_frequencies_it = map_u32_vector_pair_u32_u8::__Cr_find_u32_ref_const_9e35f(
                &raw const (*(*(*this).data_).module).instruction_frequencies,
                &raw const (*this).function_index_,
            );
            if __Cr_op_eq_T_T_70eaf::<u32, vector_pair_u32_u8, __tree_node_0184>(
                instruction_frequencies_it,
                map_u32_vector_pair_u32_u8::end_const::<__tree_node_0184>(
                    &raw const (*(*(*this).data_).module).instruction_frequencies,
                ),
            ) {
                return;
            }
            let instruction_frequencies =
                &raw const (*__map_const_iterator::<__tree_const_iterator_5075>::__Cr_op_arrow_const_d574b(
                    &raw const instruction_frequencies_it,
                ))
                .second;
            let mut call_targets: *const vector_pair_u32_CallTargetVector =
                std::ptr::null::<vector_pair_u32_CallTargetVector>();
            let call_targets_it = map_u32_8547::__Cr_find_u32_ref_const_9e35f(
                &raw const (*(*(*this).data_).module).call_targets,
                &raw const (*this).function_index_,
            );
            if __Cr_op_ne_T_T_02a41::<u32, vector_pair_u32_CallTargetVector, __tree_node_9f1a>(
                call_targets_it,
                map_u32_8547::end_const::<__tree_node_9f1a>(&raw const (*(*(*this).data_).module).call_targets),
            ) {
                call_targets =
                    &raw const (*__map_const_iterator::<__tree_const_iterator_54ee>::__Cr_op_arrow_const_d574b(
                        &raw const call_targets_it,
                    ))
                    .second;
            }
            (*this).feedback_found_ = true;
            (*this).mode_ = inlining_tree_mode::kMap;
            let wire_bytes: base_Vector_d161b<u8> =
                ((**((*(*this).data_).wire_bytes as *const *const WireBytesStorage_vtable)).GetCode)(
                    (*(*this).data_).wire_bytes,
                    rt::same_bytes(
                        (*vector_WasmFunction::op_index_const(
                            &raw const (*(*(*this).data_).module).functions,
                            (*this).function_index_ as usize,
                        ))
                        .code,
                    ),
                );
            rt::local!(decoder, Decoder);
            Decoder::ctor(decoder, wire_bytes, 0);
            let _decoder = rt::guard(decoder);
            let mut call_targets_index: usize = 0;
            let mut instruction_frequencies_index: i32 = -1;
            let mut begin_1 = vector_pair_u32_u8::begin_const(instruction_frequencies);
            let end_1 = vector_pair_u32_u8::end_const(instruction_frequencies);
            'outer: while !__Cr_op_eq_T_T_1f82b::<pair<u32, u8>>(begin_1, end_1) {
                'next: {
                    let mut parts = *begin_1.op_deref();
                    let offset = __Cr_get_T_610_8d36b::<u32, u8>(&raw mut parts);
                    let frequency = __Cr_get_T_610_04e97::<u32, u8>(&raw mut parts);
                    instruction_frequencies_index = instruction_frequencies_index.wrapping_add(1);
                    if *frequency == 0 {
                        // "Never optimize" hint.
                        break 'next;
                    }
                    rt::local!(call_targets_for_call_site, CallTargetVector);
                    CallTargetVector::ctor::<{ base_kInlineSize_b0ac7 }>(call_targets_for_call_site);
                    let _call_targets_for_call_site = rt::guard(call_targets_for_call_site);
                    Decoder::consume_bytes(
                        decoder,
                        (*offset).wrapping_sub(Decoder::pc_offset(decoder)),
                        c"skip".as_ptr(),
                    );
                    // Break if {offset} points past the end of the function.
                    if !Decoder::more(decoder) {
                        if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                            PrintF(
                                c"(function %d: instruction-hint offset %d OOB, ignoring the rest)\n".as_ptr(),
                                rt::va!((*this).function_index_, *offset),
                            );
                        }
                        break 'outer;
                    }
                    match Decoder::consume_u8(decoder, c"uint8_t".as_ptr()) as WasmOpcode {
                        kExprCallFunction | kExprReturnCall => 'switch: {
                            // For direct calls, find the call target in the wire bytes.
                            let mut function_index = Decoder::consume_u32v(decoder, c"function index".as_ptr());
                            if Decoder::failed(decoder) {
                                if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                    PrintF(
                                        c"(function %d: reached end of function, ignoring the rest of the hints)"
                                            .as_ptr(),
                                        rt::va!((*this).function_index_),
                                    );
                                }
                                break 'switch;
                            }
                            if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                PrintF(
                                    c"(function %d: found direct call to %d at offset %d)\n".as_ptr(),
                                    rt::va!((*this).function_index_, function_index, *offset),
                                );
                            }
                            CallTargetVector::emplace_back_u32_ref(
                                call_targets_for_call_site,
                                &raw mut function_index,
                                &mut 100,
                            );
                        }
                        kExprCallIndirect | kExprReturnCallIndirect | kExprCallRef | kExprReturnCallRef => 'switch: {
                            if call_targets.is_null() {
                                if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                    PrintF(
                                        c"(function %d: no call targets, skipping instruction frequencies)\n".as_ptr(),
                                        rt::va!((*this).function_index_),
                                    );
                                }
                                // No call targets, do not inline.
                                break 'switch;
                            }
                            // Find the call targets vector that corresponds to this offset.
                            // Both call_targets and instruction_frequencies are ordered by
                            // offset.
                            while call_targets_index < vector_pair_u32_CallTargetVector::size(call_targets)
                                && (*vector_pair_u32_CallTargetVector::op_index_const(call_targets, call_targets_index))
                                    .first
                                    < *offset
                            {
                                if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                    PrintF(c"(function %d: no instruction frequencies or direct call at offset %d, skipping call targets)\n".as_ptr(), rt::va!((*this).function_index_, *offset));
                                }
                                call_targets_index = call_targets_index.wrapping_add(1);
                            }
                            // Did not find call targets.
                            if call_targets_index >= vector_pair_u32_CallTargetVector::size(call_targets)
                                || (*vector_pair_u32_CallTargetVector::op_index_const(call_targets, call_targets_index))
                                    .first
                                    != *offset
                            {
                                if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                    PrintF(c"(function %d: no call targets at offset %d, skipping instruction frequencies)\n".as_ptr(), rt::va!((*this).function_index_, *offset));
                                }
                                break 'switch;
                            }
                            if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                PrintF(
                                    c"(function %d: found indirect call at offset %d)\n".as_ptr(),
                                    rt::va!((*this).function_index_, *offset),
                                );
                            }
                            CallTargetVector::base_op_assign_T_c2471(
                                call_targets_for_call_site,
                                &raw const (*vector_pair_u32_CallTargetVector::op_index_const(
                                    call_targets,
                                    call_targets_index,
                                ))
                                .second,
                            );
                        }
                        _ => {
                            if (*v8_flags.p()).trace_wasm_compilation_hints.to_bool() {
                                PrintF(
                                    c"(function %d: hint at offset %d does not map to a call instruction, ignoring)\n"
                                        .as_ptr(),
                                    rt::va!((*this).function_index_, *offset),
                                );
                            }
                        }
                    }
                    if Decoder::failed(decoder) {
                        break 'outer;
                    }
                    if CallTargetVector::empty(call_targets_for_call_site) {
                        break 'next;
                    }
                    let mut has_non_inlineable_targets = false;
                    let mut function_calls = Zone::AllocateVector::<*mut Self>(
                        (*(*this).data_).zone,
                        CallTargetVector::size(call_targets_for_call_site),
                    );
                    // A hint of 127 is interpreted as "always optimize" so we assign it to
                    // infinity.
                    // A hint of 0 has already been handled as "never optimize".
                    // For the range 1-64, the formula for the hint is
                    // f = log_2(n/N) + 32, where (n/N) is the relative call count for this
                    // function offset. Therefore (n/N) = 2^(f - 32).
                    let relative_call_count_for_offset: f64 = if *frequency == 127 {
                        f64::INFINITY
                    } else {
                        pow_i32_i32_0(2, (*frequency as i32).wrapping_sub(32))
                    };
                    let mut i: usize = 0;
                    while i < function_calls.size() {
                        'next2: {
                            let relative_call_count_for_call =
                                (*CallTargetVector::op_index(call_targets_for_call_site, i)).call_frequency_percent
                                    as f64
                                    / 100.0
                                    * relative_call_count_for_offset;
                            let callee_index =
                                (*CallTargetVector::op_index(call_targets_for_call_site, i)).function_index;
                            if callee_index < (*(*(*this).data_).module).num_imported_functions
                                || callee_index as usize
                                    >= vector_WasmFunction::size(&raw const (*(*(*this).data_).module).functions)
                            {
                                has_non_inlineable_targets = true;
                            }
                            if callee_index as usize
                                >= vector_WasmFunction::size(&raw const (*(*(*this).data_).module).functions)
                            {
                                // The hint is out-of-bounds.
                                *function_calls.op_index(i) = std::ptr::null_mut::<Self>();
                                break 'next2;
                            }
                            let code_length: u32 = if (callee_index as usize)
                                < vector_WasmFunction::size(&raw const (*(*(*this).data_).module).functions)
                            {
                                (*vector_WasmFunction::op_index_const(
                                    &raw const (*(*(*this).data_).module).functions,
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
                            *function_calls.op_index(i) = Zone::New_InliningTree(
                                (*(*this).data_).zone,
                                (*this).data_,
                                callee_index,
                                relative_call_count_for_call * (*this).relative_call_count_,
                                code_length as i32,
                                (*this).function_index_,
                                instruction_frequencies_index,
                                i as i32,
                                (*this).depth_.wrapping_add(1),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    map_u32_4b6c::emplace_u32_ref_cdf0(
                        &raw mut (*this).function_calls_map_.base,
                        offset,
                        &raw mut function_calls,
                    );
                    map_u32_bool_962b::emplace_u32_ref_bool_ref(
                        &raw mut (*this).has_non_inlineable_targets_map_.base,
                        offset,
                        &raw mut has_non_inlineable_targets,
                    );
                }
                __wrap_iter_const_pair_u32_u8_ptr::__Cr_op_inc_9f5ff(&raw mut begin_1);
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
        op_lt_partial_ordering(
            op_cmp_f64_u32_f64_u32(
                __Cr_make_pair_T_T_525_9be21::<f64, u32>(InliningTree::score(t1), InliningTree::function_index(t2)),
                __Cr_make_pair_T_T_525_9be21::<f64, u32>(InliningTree::score(t2), InliningTree::function_index(t1)),
            ),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl InliningTree {
    /// Recursively expand the tree by expanding this node and children nodes etc.
    /// Nodes are prioritized by their `score`. Expansion continues until
    /// `kMaxInlinedCount` nodes are expanded or `budget` (in wire-bytes size) is
    /// depleted.
    pub unsafe fn FullyExpand(this: *mut Self) {
        let initial_wire_byte_size = (*vector_WasmFunction::op_index_const(
            &raw const (*(*(*this).data_).module).functions,
            (*this).function_index_ as usize,
        ))
        .code
        .length() as usize;
        let mut inlined_wire_byte_count: usize = 0;
        let mut queue = priority_queue_InliningTree_ptr_6346::new();
        let _queue = rt::guard(&raw mut queue);
        priority_queue_InliningTree_ptr_6346::__Cr_push_InliningTree_ptr_ref_47110(&raw mut queue, this);
        let mut inlined_count: i32 = 0;
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*((*(*this).data_).module as *mut WasmModule)).type_feedback.mutex,
        ));
        while !priority_queue_InliningTree_ptr_6346::__Cr_empty_const_b9449(&raw const queue)
            && inlined_count < Self::kMaxInlinedCount
        {
            let top = *priority_queue_InliningTree_ptr_6346::__Cr_top_const_44901(&raw const queue);
            if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                if top != this {
                    PrintF(c"[function %d: in function %d, considering call #%d, case #%d, to function %d (relative_call_count=%lf, size=%d, score=%lf)... ".as_ptr(), rt::va!((*(*this).data_).topmost_caller_index, (*top).caller_index_, (*top).feedback_slot_, (*top).case_, (*top).function_index_ as i32, (*top).relative_call_count_, (*top).wire_byte_size_, Self::score(top)));
                } else {
                    PrintF(
                        c"[function %d: expanding topmost caller... ".as_ptr(),
                        rt::va!((*(*this).data_).topmost_caller_index),
                    );
                }
            }
            priority_queue_InliningTree_ptr_6346::__Cr_pop_af93f(&raw mut queue);
            if (*top).function_index_ < (*(*(*this).data_).module).num_imported_functions {
                if (*v8_flags.p()).trace_wasm_inlining.to_bool() && top != this {
                    PrintF(c"imported function]\n".as_ptr(), rt::va!());
                }
                continue;
            }
            // Key idea: inlining hot calls is good, inlining big functions is bad,
            // so inline when a candidate is "hotter than it is big". Exception:
            // tiny candidates can get inlined regardless of their call count.
            if (*top).wire_byte_size_ >= 12 && !(*v8_flags.p()).wasm_inlining_ignore_call_counts.to_bool() {
                if Self::score(top) < 0.0001 {
                    if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                        PrintF(c"not called often enough]\n".as_ptr(), rt::va!());
                    }
                    continue;
                }
            }
            if top != this && !Self::SmallEnoughToInline(top, initial_wire_byte_size, inlined_wire_byte_count) {
                if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                    PrintF(c"not enough inlining budget]\n".as_ptr(), rt::va!());
                }
                continue;
            }
            if (*v8_flags.p()).trace_wasm_inlining.to_bool() && top != this {
                PrintF(c"decided to inline! ".as_ptr(), rt::va!());
            }
            Self::Inline(top);
            inlined_count = inlined_count.wrapping_add(1);
            // For tiny functions, inlining may actually decrease generated code size
            // because we have one less call and don't need to push arguments, etc.
            // Subtract a little bit from the code size increase, such that inlining
            // these tiny functions doesn't use up any of the budget.
            let kOneLessCall: i32 = 6; // Guesstimated savings per call.
            inlined_wire_byte_count =
                inlined_wire_byte_count.wrapping_add((*top).wire_byte_size_.wrapping_sub(kOneLessCall).max(0) as usize);
            if !Self::feedback_found(top) {
                if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                    PrintF(c"no feedback yet or no callees]\n".as_ptr(), rt::va!());
                }
            } else if (*top).depth_ < Self::kMaxInliningNestingDepth {
                if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                    PrintF(
                        c"queueing %zu callee(s)]\n".as_ptr(),
                        rt::va!(if Self::mode(top) == inlining_tree_mode::kVector {
                            (*top).function_calls_.size()
                        } else {
                            map_u32_4b6c::size(&raw const (*top).function_calls_map_.base)
                        }),
                    );
                }
                if Self::mode(top) == inlining_tree_mode::kVector {
                    for cases in rt::values((*top).function_calls_.begin(), (*top).function_calls_.end()) {
                        for call in rt::values(cases.begin(), cases.end()) {
                            if !call.is_null() {
                                priority_queue_InliningTree_ptr_6346::__Cr_push_InliningTree_ptr_ref_71ce5(
                                    &raw mut queue,
                                    call,
                                );
                            }
                        }
                    }
                } else {
                    let mut begin_3 = map_u32_4b6c::begin(&raw mut (*top).function_calls_map_.base);
                    let end_3 = map_u32_4b6c::end(&raw mut (*top).function_calls_map_.base);
                    while __Cr_op_ne_T_T_c0603::<
                        u32,
                        base_Vector_02473<*mut Self>,
                        __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
                    >(begin_3, end_3)
                    {
                        let mut parts =
                            *__map_iterator::<__tree_iterator_5dd4>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
                        let cases = __Cr_get_T_610_04e97::<u32, base_Vector_02473<*mut Self>>(&raw mut parts);
                        for call in rt::values((*cases).begin(), (*cases).end()) {
                            if !call.is_null() {
                                priority_queue_InliningTree_ptr_6346::__Cr_push_InliningTree_ptr_ref_71ce5(
                                    &raw mut queue,
                                    call,
                                );
                            }
                        }
                        __map_iterator::<__tree_iterator_5dd4>::op_inc(&raw mut begin_3);
                    }
                }
            } else if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                PrintF(c"max inlining depth reached]\n".as_ptr(), rt::va!());
            }
        }
        if (*v8_flags.p()).trace_wasm_inlining.to_bool()
            && !priority_queue_InliningTree_ptr_6346::__Cr_empty_const_b9449(&raw const queue)
        {
            PrintF(
                c"[function %d: too many inlining candidates, stopping...]\n".as_ptr(),
                rt::va!((*(*this).data_).topmost_caller_index),
            );
        }
    }

    /// Returns true if there is still enough budget left to inline the current
    /// candidate given the initial graph size and the already inlined wire bytes.
    pub unsafe fn SmallEnoughToInline(
        this: *mut Self,
        initial_wire_byte_size: usize,
        mut inlined_wire_byte_count: usize,
    ) -> bool {
        if (*this).wire_byte_size_ > (*v8_flags.p()).wasm_inlining_max_size.to_usize() as i32 {
            return false;
        }
        // For tiny functions, let's be a bit more generous.
        // TODO(dlehmann): Since we don't use up budget (i.e., increase
        // `inlined_wire_byte_count` see above) for very tiny functions, we might be
        // able to remove/simplify this code in the future.
        if (*this).wire_byte_size_ < 12 {
            if inlined_wire_byte_count > 100 {
                inlined_wire_byte_count = inlined_wire_byte_count.wrapping_sub(100);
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
        let budget_small_function = (*v8_flags.p())
            .wasm_inlining_min_budget
            .to_usize()
            .max(rt::f64_to_usize((*(*this).data_).max_growth_factor * initial_wire_byte_size as f64));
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
            (*(*this).data_).budget_cap.max(rt::f64_to_usize(initial_wire_byte_size as f64 * 1.1));
        let total_size =
            initial_wire_byte_size.wrapping_add(inlined_wire_byte_count).wrapping_add((*this).wire_byte_size_ as usize);
        if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
            PrintF(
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
