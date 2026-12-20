// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-interpreter-frame-state.cc, src/maglev/maglev-interpreter-frame-state.h
// What libv8.so has in another form than src/maglev/maglev_interpreter_frame_state.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};

impl LoopMergePointInterpreterFrameState {
    /// Merges a frame-state that might not be mergable, in which case we need to
    /// re-compile the loop again. Calls FinishBlock only if the merge succeeded.
    pub unsafe fn try_merge_loop(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        loop_end_state: *mut InterpreterFrameState,
        finish_block: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock>>,
        backedge_deopt_frame: *mut DeoptFrame,
    ) -> bool {
        // This should be the last predecessor we try to merge.
        // TODO(olivf): This could be done faster by consulting loop_effects
        if !KnownNodeAspects::is_compatible_with_loop_header(
            InterpreterFrameState::known_node_aspects_mut(loop_end_state),
            (*this).base.known_node_aspects.deref(),
        ) {
            let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
            if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        *t.p() = Tracer::new(info);
                        t.live()
                    });
                    TraceLogger::shl_i8(
                        TraceLogger::shl_2(t_2.live(), TraceColor::Red),
                        rt::literal(b"Merging failed, peeling loop instead... \0"),
                    );
                }
            }
            return false;
        }
        let mut phis_can_merge = true;
        CompactInterpreterFrameState::for_each_value_mut_2(&raw mut (*this).base.frame_state, compilation_unit, {
            let phis_can_merge = &raw mut phis_can_merge;
            move |value: *mut ValueNode, reg: Register| {
                if !NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*value).base.base) {
                    return;
                }
                let phi = NodeBase::cast_mut::<Phi>(&raw mut (*value).base.base);
                if !Phi::is_loop_phi(phi) {
                    return;
                }
                if Phi::merge_state_mut(phi) != this as *mut MergePointInterpreterFrameState {
                    return;
                }
                let old_type = KnownNodeAspects::get_type_unchecked(
                    (*this).base.known_node_aspects.arrow(),
                    broker,
                    phi as *mut ValueNode,
                );
                if old_type != node_type::UNKNOWN {
                    let new_type = KnownNodeAspects::get_type_unchecked(
                        InterpreterFrameState::known_node_aspects_mut(loop_end_state),
                        broker,
                        (*loop_end_state).get(reg),
                    );
                    // TODO(428667907): Ideally we should bail out early for the kNone type.
                    if !node_type_is(new_type, old_type, NodeTypeIsVariant::AllowNone) {
                        if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                            {
                                rt::temp!(t, Tracer);
                                rt::temp!(t_2, TraceLogger);
                                TraceLogger::construct(t_2.p(), {
                                    *t.p() = Tracer::new(MaglevCompilationUnit::info(compilation_unit));
                                    t.live()
                                });
                                TraceLogger::shl(
                                    TraceLogger::shl_i8(
                                        TraceLogger::shl_2(
                                            TraceLogger::shl_i8(
                                                TraceLogger::shl_2(
                                                    TraceLogger::shl_i8(t_2.live(), rt::literal(b"Cannot merge \0")),
                                                    &raw const new_type,
                                                ),
                                                rt::literal(b" into \0"),
                                            ),
                                            &raw const old_type,
                                        ),
                                        rt::literal(b" for r\0"),
                                    ),
                                    reg.index(),
                                );
                            }
                        }
                        *phis_can_merge = false;
                    }
                }
            }
        });
        if !phis_can_merge {
            return false;
        }
        if !MergePointInterpreterFrameState::is_resumable_loop(this as *const MergePointInterpreterFrameState)
            && (MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph))
                || (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).is_non_eager_inlining_enabled)
        {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).backedge_known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone(InterpreterFrameState::known_node_aspects_mut(loop_end_state)))
                    .0,
            );
        }
        (*this).backedge_deopt_frame = backedge_deopt_frame;
        let loop_end_block = function_2::call::<*mut BasicBlock>(finish_block);
        let input = (*this).base.predecessor_count.wrapping_sub(1) as i32;
        BasicBlock::set_predecessor_id(loop_end_block, input);
        *(*this).base.predecessors.offset(input as isize) = loop_end_block;
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_i8(
                    TraceLogger::shl_2(t_2.live(), TraceColor::Red),
                    rt::literal(b"Next peeling not needed due to compatible state.\0"),
                );
            }
        }
        CompactInterpreterFrameState::for_each_value_mut_2(
            &raw mut (*this).base.frame_state,
            compilation_unit,
            move |value: *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    value,
                    (*loop_end_state).get(reg),
                    reg,
                    (*this).base.known_node_aspects.get(),
                );
                MergePointInterpreterFrameState::merge_loop_value(
                    this as *mut MergePointInterpreterFrameState,
                    graph,
                    is_tracing,
                    reg,
                    InterpreterFrameState::known_node_aspects_mut(loop_end_state),
                    value,
                    (*loop_end_state).get(reg),
                );
                print_after_merge(graph, is_tracing, value, (*this).base.known_node_aspects.get());
            },
        );
        (*this).base.predecessors_so_far = (*this).base.predecessors_so_far.wrapping_add(1);
        MergePointInterpreterFrameState::clear_known_node_aspects(this as *mut MergePointInterpreterFrameState);
        true
    }
}
