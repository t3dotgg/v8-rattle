// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-effects-computation.cc, src/compiler/turboshaft/csa-effects-computation.h

use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_effects_analyzer::{BuiltinAllocateEffect, BuiltinsEffectsAnalyzer};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, OpIndex, UntaggedUnionWord64, V};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ConstantOp, OP_MASK_T_MASK_1095216660735, OpMaskT30064771154, OpMaskT34359738450, Opcode, Operation,
    TSCallDescriptor, TailCallOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, is_heap_object};
use crate::src::objects::casting::trusted_cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::CastTraitsCode;
use crate::src::runtime::runtime::{CAN_TRIGGER_GC, FunctionId};
use crate::src::zone::zone::Zone;

// This phase computes which builtins can allocate, and make this information
// available to the JavaScript pipeline, in order to prevent bugs caused by
// "forgetting to mark a Call as can_allocate". Currently, this is just used for
// DCHECKing the can_allocate flag of builtin calls in Turboshaft and Maglev, but
// we could also use this to automatically set the can_allocate property for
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
// Runtime::CAN_TRIGGER_GC).
// And to compute 3, when compiling each builtin, we record all of the builtins
// that they call. Once we've done this for all builtins, we call
// BuiltinsEffectsAnalyzer::finalize, which compute which builtins can allocate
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftCsaEffectsComputation".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for CsaEffectsComputationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { CsaEffectsComputationPhase::phase_name() }
}

impl SynchronizationPointName for CsaEffectsComputationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        CsaEffectsComputationPhase::synchronization_point_name()
    }
}

/// Just a wrapper around calls to unify CallOp and TailCallOp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallView {
    pub target: V<UntaggedUnionWord64>,
    pub arguments: ConstVector<OpIndex>,
    pub descriptor: *const TSCallDescriptor,
}

impl CallView {
    #[inline]
    pub unsafe fn new(op: *const Operation) -> Self {
        let mut this = Self {
            target: V::<UntaggedUnionWord64>::new(),
            arguments: ConstVector::<OpIndex>::new(),
            descriptor: std::ptr::null::<TSCallDescriptor>(),
        };
        match (*op).opcode {
            Opcode::Call => {
                let call = Operation::cast_const::<CallOp>(op);
                this.target = CallOp::callee(call);
                this.arguments = CallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            Opcode::TailCall => {
                let call = Operation::cast_const::<TailCallOp>(op);
                this.target = V::<UntaggedUnionWord64>::from_op_index(TailCallOp::callee(call));
                this.arguments = TailCallOp::arguments(call);
                this.descriptor = (*call).descriptor;
                this
            }
            _ => unreachable!(),
        }
    }
}

pub unsafe fn try_get_builtin(node: V<Any>, graph: *mut Graph) -> optional<i32> {
    let target_obj_cst = Operation::try_cast_mut_op_mask_t::<ConstantOp, { OpMaskT34359738450::VALUE }>(Graph::get_mut(
        graph, node.base,
    )) as *const ConstantOp;
    if !target_obj_cst.is_null() {
        let target_obj = ConstantOp::handle(target_obj_cst);
        if is_heap_object::<Code, CastTraitsCode>(target_obj) {
            let target_code = trusted_cast::<Handle<HeapObject>, Handle<Code>, Code, HeapObject>(target_obj);
            if Code::is_builtin(target_code.arrow().arrow()) {
                return optional::from_v(Code::builtin_id(target_code.arrow().arrow()));
            }
        }
    }
    optional::<i32>::new_2()
}

pub unsafe fn analyze_call(
    call: CallView,
    called_builtins: *mut UnorderedSetI32EqualTo,
    can_allocate: *mut BuiltinAllocateEffect,
    graph: *mut Graph,
    current_builtin: Builtin,
) {
    if matches!(*can_allocate, BuiltinAllocateEffect::Yes) {
        // No need to bother with allocations through builtin calls: this builtin
        // allocates directly.
        return;
    }
    let target = call.target;
    let mut builtin = try_get_builtin(V::<Any>::from_v_call_target(target), graph);
    if builtin.to_bool() {
        if *optional::<i32>::deref_mut(&raw mut builtin) == current_builtin {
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
                if *(CAN_TRIGGER_GC.p() as *const bool)
                    .offset(*optional::<FunctionId>::value_mut(&raw mut runtime_function_id) as isize)
                    && !matches!(*optional::<FunctionId>::value_mut(&raw mut runtime_function_id), FunctionId::Abort)
                {
                    *can_allocate = BuiltinAllocateEffect::Yes;
                }
                return;
            } else {
                UnorderedSetI32EqualTo::insert_x_builtin(called_builtins, optional::<i32>::deref_mut(&raw mut builtin));
                *can_allocate = BuiltinAllocateEffect::MaybeWithBuiltinCall;
                return;
            }
        }
    } else if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT30064771154::VALUE }>(
        Graph::get_mut(graph, target.base),
    ) {
        // External functions cannot allocate without conservative stack scanning.
        return;
    }
    *can_allocate = BuiltinAllocateEffect::Yes;
}

impl CsaEffectsComputationPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        // We need to unpark the local heap so that we can look if HeapConstants are
        // builtin code or not.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(PipelineData::broker(data), true));
        let builtin = OptimizedCompilationInfo::builtin(PipelineData::info(data));
        let mut can_allocate = BuiltinAllocateEffect::No;
        rt::scoped!(UnorderedSetI32EqualTo, called_builtins = UnorderedSetI32EqualTo::new());
        let range = Graph::all_operations(PipelineData::graph(data));
        let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Graph>::deref(&raw mut begin) as *const Operation;
            match (*op).opcode {
                Opcode::Allocate => {
                    can_allocate = BuiltinAllocateEffect::Yes;
                }
                Opcode::Call | Opcode::TailCall => {
                    analyze_call(
                        CallView::new(op),
                        &raw mut called_builtins,
                        &raw mut can_allocate,
                        PipelineData::graph(data),
                        builtin,
                    );
                }
                _ => {}
            }
            OperationIterator::<*mut Graph>::inc(&raw mut begin);
        }
        {
            rt::temp!(t, UnorderedSetI32EqualTo);
            BuiltinsEffectsAnalyzer::register_initial_effects(
                Isolate::builtins_effects_analyzer(PipelineData::isolate(data)),
                builtin,
                can_allocate,
                {
                    UnorderedSetI32EqualTo::construct_copy(t.p(), &raw const called_builtins);
                    t.live()
                },
            );
        }
    }
}

impl Run for CsaEffectsComputationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        CsaEffectsComputationPhase::run(this, data, temp_zone)
    }
}
