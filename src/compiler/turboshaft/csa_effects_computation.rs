// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/csa-effects-computation.cc, src/compiler/turboshaft/csa-effects-computation.h

use crate::lib::optional::optional_2;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetBuiltin;
use crate::src::base::logging::unreachable;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_effects_analyzer::BuiltinAllocateEffect;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, CallTarget, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ConstantOp, OP_MASK_T_MASK_1095216660735, OpMaskT, Opcode, Operation, TSCallDescriptor, TailCallOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::handles::handles::{Handle_2, is_heap_object};
use crate::src::objects::casting::trusted_cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::CastTraitsCode;
use crate::src::runtime::runtime::{CAN_TRIGGER_GC, FunctionId};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftCsaEffectsComputation".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftCsaEffectsComputation") }
}

/// Just a wrapper around calls to unify CallOp and TailCallOp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallView {
    pub target: V<CallTarget>,
    pub arguments: Vector<OpIndex>,
    pub descriptor: Ptr<TSCallDescriptor>,
}

impl CallView {
    #[inline]
    pub unsafe fn new(op: Ptr<Operation>) -> Self {
        let mut this = Self { target: V::new(), arguments: Vector::new(), descriptor: Ptr::null() };
        match op.opcode {
            Opcode::Call => {
                let call = (*op).cast::<CallOp>();
                this.target = call.callee();
                this.arguments = call.arguments();
                this.descriptor = call.descriptor;
                this
            }
            Opcode::TailCall => {
                let call = (*op).cast::<TailCallOp>();
                this.target = V::<CallTarget>::from_op_index(call.callee());
                this.arguments = call.arguments();
                this.descriptor = call.descriptor;
                this
            }
            _ => unreachable!(),
        }
    }
}

pub unsafe fn try_get_builtin(node: V<Any>, graph: Ptr<Graph>) -> optional_2<i32> {
    let target_obj_cst = graph
        .get_mut(node.base)
        .try_cast_mut_op_mask_t::<ConstantOp, { OpMaskT::<ConstantOp, 0xff000000ff, 34359738451>::VALUE }>();
    if !target_obj_cst.is_null() {
        let target_obj = target_obj_cst.handle();
        if is_heap_object::<Code, CastTraitsCode>(target_obj) {
            let target_code = trusted_cast::<Code, HeapObject, _, Handle_2<Code>>(target_obj);
            if target_code.is_builtin() {
                return optional_2::from_value(target_code.builtin_id());
            }
        }
    }
    optional_2::new()
}

pub unsafe fn analyze_call(
    call: CallView,
    called_builtins: Ptr<UnorderedSetBuiltin>,
    can_allocate: Ptr<BuiltinAllocateEffect>,
    graph: Ptr<Graph>,
    current_builtin: Builtin,
) {
    if matches!(*can_allocate, BuiltinAllocateEffect::Yes) {
        // No need to bother with allocations through builtin calls: this builtin
        // allocates directly.
        return;
    }
    let target = call.target;
    let builtin = try_get_builtin(V::<Any>::from_v_call_target(target), graph);
    if builtin.to_bool() {
        if *builtin.deref_mut() == current_builtin {
            // Recursive call, no need to record anything.
            return;
        } else {
            let runtime_function_id = call.descriptor.descriptor.runtime_function_id();
            if runtime_function_id.to_bool() {
                // We special case Abort, which can allocate, but always result from
                // something unexpected already having happened, and never resumes
                // execution afterwards. This could lead to the GC seeing uninitialized
                // memory, which is unfortunate, but it's better this way rather than
                // having over-conservative effects because we try to terminate execution
                // cleanly through Abort rather than just segfaulting abruptly.
                if *CAN_TRIGGER_GC.p().cast::<bool>().offset(*runtime_function_id.value_mut() as isize)
                    && !matches!(*runtime_function_id.value_mut(), FunctionId::Abort)
                {
                    *can_allocate.m() = BuiltinAllocateEffect::Yes;
                }
                return;
            } else {
                called_builtins.insert_copy_4(builtin.deref_mut());
                *can_allocate.m() = BuiltinAllocateEffect::MaybeWithBuiltinCall;
                return;
            }
        }
    } else if graph
        .get_mut(target.base)
        .is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 30064771155>::VALUE }>()
    {
        // External functions cannot allocate without conservative stack scanning.
        return;
    }
    *can_allocate.m() = BuiltinAllocateEffect::Yes;
}

impl CsaEffectsComputationPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        // We need to unpark the local heap so that we can look if HeapConstants are
        // builtin code or not.
        rt::object!(scope = UnparkedScopeIfNeeded::construct(data.broker(), true));
        let builtin = data.info().builtin();
        let mut can_allocate = BuiltinAllocateEffect::No;
        rt::scoped!(UnorderedSetBuiltin, called_builtins = UnorderedSetBuiltin::new());
        let range = data.graph().all_operations_mut();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref();
            match op.opcode {
                Opcode::Allocate => {
                    can_allocate = BuiltinAllocateEffect::Yes;
                }
                Opcode::Call | Opcode::TailCall => {
                    analyze_call(CallView::new(op), called_builtins.p(), can_allocate.p(), data.graph(), builtin);
                }
                _ => {}
            }
            begin.inc();
        }
        rt::temp!(t, UnorderedSetBuiltin);
        data.isolate().builtins_effects_analyzer().register_initial_effects(builtin, can_allocate, {
            t.p().construct_copy(called_builtins.p());
            t.live()
        });
    }
}
