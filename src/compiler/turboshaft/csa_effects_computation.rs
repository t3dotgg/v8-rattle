// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-effects-computation.cc, src/compiler/turboshaft/csa-effects-computation.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_effects_analyzer::{
    BuiltinAllocateEffect, BuiltinsEffectsAnalyzer, builtin_allocate_effect,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, CallTarget, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ConstantOp, OpMaskT_ConstantOp_5c42, OpMaskT_ConstantOp_9d80, Operation, TSCallDescriptor, TailCallOp,
    opcode, turboshaft_mask_dc9b0,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Is_Code_HeapObject;
use crate::src::objects::casting::internal_TrustedCast_T_SourceLocation_390_77a4d;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::runtime::runtime::{Runtime, Runtime_kCanTriggerGC};
use crate::src::zone::zone::Zone;

/// Just a wrapper around calls to unify CallOp and TailCallOp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallView {
    pub target: V<CallTarget>,
    pub arguments: base_Vector_d161b<OpIndex>,
    pub descriptor: *const TSCallDescriptor,
}

impl CallView {
    #[inline]
    pub unsafe fn new(op: *const Operation) -> Self {
        let mut this = Self {
            target: V::<CallTarget>::new(),
            arguments: base_Vector_d161b::<OpIndex>::new(),
            descriptor: std::ptr::null::<TSCallDescriptor>(),
        };
        match (*op).opcode {
            opcode::kCall => {
                let call = Operation::Cast_const::<CallOp>(op);
                this.target = CallOp::callee(call);
                this.arguments = CallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            opcode::kTailCall => {
                let call = Operation::Cast_const::<TailCallOp>(op);
                this.target = V::<CallTarget>::new_OpIndex(TailCallOp::callee(call));
                this.arguments = TailCallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub unsafe fn TryGetBuiltin(node: V<Any>, graph: *mut Graph) -> __Cr_optional_15d95<i32> {
    let target_obj_cst = Operation::turboshaft_TryCast_1029_8d7fb::<
        ConstantOp,
        { OpMaskT_ConstantOp_9d80::turboshaft_value_a722d },
    >(Graph::Get(graph, node.base)) as *const ConstantOp;
    if !target_obj_cst.is_null() {
        let target_obj = ConstantOp::handle(target_obj_cst);
        if Is_Code_HeapObject(target_obj) {
            let target_code = internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, Code>(
                target_obj,
                SourceLocation::CurrentIfDebug(),
            );
            if Code::is_builtin(target_code.internal_op_arrow_const_e867b().op_arrow()) {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(Code::builtin_id(
                    target_code.internal_op_arrow_const_e867b().op_arrow(),
                ));
            }
        }
    }
    __Cr_optional_15d95::<i32>::__Cr_new_fc009()
}

pub unsafe fn AnalyzeCall(
    call: CallView,
    called_builtins: *mut unordered_set_i32,
    can_allocate: *mut BuiltinAllocateEffect,
    graph: *mut Graph,
    current_builtin: Builtin,
) {
    if *can_allocate == builtin_allocate_effect::kYes {
        // No need to bother with allocations through builtin calls: this builtin
        // allocates directly.
        return;
    }
    let target = call.target;
    let mut builtin = TryGetBuiltin(V::<Any>::new_T::<CallTarget>(target), graph);
    if builtin.__Cr_to_bool_const_b2e93() {
        if *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut builtin) == current_builtin {
            // Recursive call, no need to record anything.
            return;
        } else {
            let mut runtime_function_id = CallDescriptor::runtime_function_id((*call.descriptor).descriptor);
            if runtime_function_id.__Cr_to_bool_const_b2e93() {
                // We special case Abort, which can allocate, but always result from
                // something unexpected already having happened, and never resumes
                // execution afterwards. This could lead to the GC seeing uninitialized
                // memory, which is unfortunate, but it's better this way rather than
                // having over-conservative effects because we try to terminate execution
                // cleanly through Abort rather than just segfaulting abruptly.
                if *(Runtime_kCanTriggerGC.p() as *const bool)
                    .offset(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut runtime_function_id) as isize)
                    && *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut runtime_function_id) != Runtime::kAbort
                {
                    *can_allocate = builtin_allocate_effect::kYes;
                }
                return;
            } else {
                unordered_set_i32::__Cr_insert_T_3b24b(
                    called_builtins,
                    __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut builtin),
                );
                *can_allocate = builtin_allocate_effect::kMaybeWithBuiltinCall;
                return;
            }
        }
    } else if Operation::turboshaft_Is_const_1005_782df::<
        { turboshaft_mask_dc9b0 },
        { OpMaskT_ConstantOp_5c42::turboshaft_value_e1b5a },
    >(Graph::Get(graph, target.base))
    {
        // External functions cannot allocate without conservative stack scanning.
        return;
    }
    *can_allocate = builtin_allocate_effect::kYes;
}

impl CsaEffectsComputationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // We need to unpark the local heap so that we can look if HeapConstants are
        // builtin code or not.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, PipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        let builtin = OptimizedCompilationInfo::builtin(PipelineData::info(data));
        let mut can_allocate = builtin_allocate_effect::kNo;
        let mut called_builtins = unordered_set_i32::new();
        let _called_builtins = rt::guard(&raw mut called_builtins);
        let range_1 = Graph::AllOperations(PipelineData::graph(data));
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op =
                Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(&raw mut begin_1) as *const Operation;
            match (*op).opcode {
                opcode::kAllocate => {
                    can_allocate = builtin_allocate_effect::kYes;
                }
                opcode::kCall | opcode::kTailCall => {
                    AnalyzeCall(
                        CallView::new(op),
                        &raw mut called_builtins,
                        &raw mut can_allocate,
                        PipelineData::graph(data),
                        builtin,
                    );
                }
                _ => {}
            }
            Graph_OperationIterator::<*mut Graph>::turboshaft_op_inc_42595(&raw mut begin_1);
        }
        {
            rt::temp!(t_1, unordered_set_i32);
            BuiltinsEffectsAnalyzer::RegisterInitialEffects(
                Isolate::builtins_effects_analyzer(PipelineData::isolate(data)),
                builtin,
                can_allocate,
                {
                    unordered_set_i32::ctor_unordered_set_Builtin_ref(t_1.p(), &raw const called_builtins);
                    t_1.live()
                },
            );
        }
    }
}

// This phase computes which builtins can allocate, and make this information
// available to the JavaScript pipeline, in order to prevent bugs caused by
// "forgetting to mark a Call as CanAllocate". Currently, this is just used for
// DCHECKing the CanAllocate flag of builtin calls in Turboshaft and Maglev, but
// we could also use this to automatically set the CanAllocate property for
// builtins (ie, in turboshaft/builtin-call-descriptors.h).
//
// The idea of the analysis is simple: a builtin can allocate if
//
//   1- its graph contains AllocateOp
//   2- or, it calls a runtime function that can allocate
//   3- or, it calls a builtin that can allocate.
//
// 1. and 2. are trivial to compute: we just iterate the graph and look at all
// operations for AllocateOp or runtime calls (and then we use
// Runtime::kCanTriggerGC).
// And to compute 3, when compiling each builtin, we record all of the builtins
// that they call. Once we've done this for all builtins, we call
// BuiltinsEffectsAnalyzer::Finalize, which compute which builtins can allocate
// based on whether the builtins they call can or can't allocate.
//
// Note that for now, we're just interested in which builtins can allocate, but,
// long-term, we could expand this analysis to compute other side-effects for
// builtins, in particular reads and writes for parameters and arbitrary memory.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaEffectsComputationPhase {
    pub _empty: u8,
}

impl CsaEffectsComputationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaEffectsComputation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftCsaEffectsComputation".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        }
    }
}
