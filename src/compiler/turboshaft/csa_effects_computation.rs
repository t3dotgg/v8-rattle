// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-effects-computation.cc, src/compiler/turboshaft/csa-effects-computation.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_effects_analyzer::{
    BuiltinAllocateEffect, BuiltinsEffectsAnalyzer, builtin_allocate_effect,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator_Operation_Graph};
use crate::src::compiler::turboshaft::index::{V_Any, V_CallTarget};
use crate::src::compiler::turboshaft::operations::{CallOp, ConstantOp, Operation, TSCallDescriptor, TailCallOp, opcode};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::base::iterator::iterator_range_2d0e;
use crate::src::copies::lib::__optional::optional::{optional_Builtin, optional_FunctionId};
use crate::src::copies::lib::unordered_set::unordered_set_Builtin;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Is_Code_HeapObject;
use crate::src::objects::casting::TrustedCast_Code_HeapObject_Handle;
use crate::src::objects::code::Code;
use crate::src::runtime::runtime::{Runtime, Runtime_kCanTriggerGC};
use crate::src::zone::zone::Zone;

// Just a wrapper around calls to unify CallOp and TailCallOp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallView {
    pub target: V_CallTarget,
    pub arguments: Vector_const_OpIndex,
    pub descriptor: *const TSCallDescriptor,
}

impl CallView {
    #[inline]
    pub unsafe fn new(op: *const Operation) -> Self {
        let mut this = Self {
            target: V_CallTarget::new(),
            arguments: Vector_const_OpIndex::new(),
            descriptor: std::ptr::null::<TSCallDescriptor>(),
        };
        match (*op).opcode {
            opcode::kCall => {
                let call: *const CallOp = Operation::Cast_CallOp_const(op);
                this.target = CallOp::callee(call);
                this.arguments = CallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            opcode::kTailCall => {
                let call: *const TailCallOp = Operation::Cast_TailCallOp(op);
                this.target = V_CallTarget::new_OpIndex(TailCallOp::callee(call));
                this.arguments = TailCallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub unsafe fn TryGetBuiltin(node: V_Any, graph: *mut Graph) -> optional_Builtin {
    let target_obj_cst = Operation::TryCast_fc2b(Graph::Get(graph, node.base)) as *const ConstantOp;
    if !target_obj_cst.is_null() {
        let target_obj = ConstantOp::handle(target_obj_cst);
        if Is_Code_HeapObject(target_obj) {
            let target_code = TrustedCast_Code_HeapObject_Handle(target_obj, SourceLocation::CurrentIfDebug());
            if Code::is_builtin(target_code.op_arrow().op_arrow()) {
                return optional_Builtin::new_Builtin_0(Code::builtin_id(target_code.op_arrow().op_arrow()));
            }
        }
    }
    optional_Builtin::new()
}

pub unsafe fn AnalyzeCall(
    call: CallView,
    called_builtins: *mut unordered_set_Builtin,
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
    let mut builtin = TryGetBuiltin(V_Any::new_CallTarget(target), graph);
    if builtin.to_bool() {
        if *optional_Builtin::op_deref(&raw mut builtin) == current_builtin {
            // Recursive call, no need to record anything.
            return;
        } else {
            let mut runtime_function_id = CallDescriptor::runtime_function_id((*call.descriptor).descriptor);
            if runtime_function_id.to_bool() {
                // We special case Abort, which can allocate, but always result from
                // something unexpected already having happened, and never resumes
                // execution afterwards. This could lead to the GC seeing uninitialized
                // memory, which is unfortunate, but it's better this way rather than
                // having over-conservative effects because we try to terminate execution
                // cleanly through Abort rather than just segfaulting abruptly.
                if *(Runtime_kCanTriggerGC.p() as *const bool)
                    .offset(*optional_FunctionId::value(&raw mut runtime_function_id) as isize)
                    && *optional_FunctionId::value(&raw mut runtime_function_id) != Runtime::kAbort
                {
                    *can_allocate = builtin_allocate_effect::kYes;
                }
                return;
            } else {
                unordered_set_Builtin::insert(called_builtins, optional_Builtin::op_deref(&raw mut builtin));
                *can_allocate = builtin_allocate_effect::kMaybeWithBuiltinCall;
                return;
            }
        }
    } else if Operation::Is_63d9(Graph::Get(graph, target.base)) {
        // External functions cannot allocate without conservative stack scanning.
        return;
    }
    *can_allocate = builtin_allocate_effect::kYes;
}

impl CsaEffectsComputationPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // We need to unpark the local heap so that we can look if HeapConstants are
        // builtin code or not.
        let mut scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(&raw mut scope, PipelineData::broker(data), true);
        let _scope = rt::guard(&raw mut scope);
        let builtin = OptimizedCompilationInfo::builtin(PipelineData::info(data));
        let mut can_allocate: BuiltinAllocateEffect = builtin_allocate_effect::kNo;
        let mut called_builtins = unordered_set_Builtin::new();
        let _called_builtins = rt::guard(&raw mut called_builtins);
        let range_1 = Graph::AllOperations(PipelineData::graph(data));
        let mut begin_1 = iterator_range_2d0e::begin(&raw const range_1);
        let end_1 = iterator_range_2d0e::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_Operation_Graph::op_deref(&raw mut begin_1);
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
            Graph_OperationIterator_Operation_Graph::op_inc(&raw mut begin_1);
        }
        {
            rt::temp!(t_1, unordered_set_Builtin);
            BuiltinsEffectsAnalyzer::RegisterInitialEffects(
                Isolate::builtins_effects_analyzer(PipelineData::isolate(data)),
                builtin,
                can_allocate,
                {
                    unordered_set_Builtin::ctor(t_1.p(), &raw const called_builtins);
                    t_1.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaEffectsComputationPhase {
    pub _empty: u8,
}

impl CsaEffectsComputationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftCsaEffectsComputation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftCsaEffectsComputation".as_ptr(), __size_: 31 }
    }
}
