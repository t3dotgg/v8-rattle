// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/random-rescheduling-phase.cc, src/compiler/turboshaft/random-rescheduling-phase.h
// What libv8.so has in another form than src/compiler/turboshaft/random_rescheduling_phase.rs, or alone.

use super::*;

impl ReschedulingReducer {
    #[inline]
    pub unsafe fn assemble_output_graph_check_exception(this: *mut Self, op: *const CheckExceptionOp) -> V<None_> {
        rt::scoped!(
            optional_2<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>,
            catch_scope =
                optional_2::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::new()
        );
        if !(*op).catch_block.is_null() {
            optional_2::<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>::emplace_assembler::<Block>(&raw mut catch_scope, Self::asm(this), &mut GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::map_to_new_graph(this as *const GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, (*op).catch_block));
        }
        if !(*op).effect_handlers.empty() {
            let output_handlers = Zone::allocate_vector::<EffectHandler>(
                AssemblerGraphVisitor_2::graph_zone(Self::asm(this)),
                (*op).effect_handlers.size(),
            );
            let mut i: i32 = 0;
            while i < (*op).effect_handlers.length() {
                (*output_handlers.index(i as usize)).tag_and_kind =
                    (*(*op).effect_handlers.index(i as usize)).tag_and_kind;
                (*output_handlers.index(i as usize)).sig = (*(*op).effect_handlers.index(i as usize)).sig;
                if !EffectHandler::is_switch((*op).effect_handlers.index(i as usize)) {
                    (*output_handlers.index(i as usize)).block = GraphVisitor::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                    >::map_to_new_graph(
                        this as *const GraphVisitor<
                            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                        >,
                        (*(*op).effect_handlers.index(i as usize)).block,
                    );
                } else {
                    (*output_handlers.index(i as usize)).block = std::ptr::null_mut::<Block>();
                }
                i += 1;
            }
            AssemblerGraphVisitor_2::set_effect_handlers_for_next_call(Self::asm(this), output_handlers);
        }
        // We only inline the DidntThrowOp (which triggers the actual
        // reduction/emission of the throwing operation), but we do not inline the
        // rest of the success block here. Inlining the rest of the success block
        // inline would cause its operations to evade rescheduling. Instead, we emit
        // a Goto to the mapped success block, allowing its operations to be
        // properly scheduled when the rescheduler visits that block later. Note
        // that this will result in the DidntThrowOp being visited twice (once here,
        // and once when the success block is processed normally). This is safe
        // because the rescheduler's `VisitOpAndUpdateMapping` will see that it has
        // already been mapped and return early without emitting it again.
        let it = OpIndexIterator::new(Block::begin((*op).didnt_throw_block), (*this).graph);
        check!(
            Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(Graph::get((*this).graph, it.deref())),
            c"graph_.Get(*it).template Is<DidntThrowOp>()"
        );
        if !GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::inline_op::<()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            it.deref(),
            (*op).didnt_throw_block,
        ) {
            AssemblerGraphVisitor_2::clear_effect_handlers(Self::asm(this));
            return V::invalid();
        }
        *FixedOpIndexSidetable::<OpState>::index_mut(&raw mut (*this).op_states, it.deref()) = OpState::Scheduled;
        AssemblerGraphVisitor_2::clear_effect_handlers(Self::asm(this));
        let successor_block = GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::map_to_new_graph(this as *const GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>, (*op).didnt_throw_block);
        if (*this).trace_scheduling {
            print_str(
                ostream::shl_i32(
                    print_str(
                        print_block_index(
                            print_str(cout.p(), c"CheckException: successor_block=".as_ptr()),
                            Block::index(successor_block),
                        ),
                        c" predecessor_count=".as_ptr(),
                    ),
                    Block::predecessor_count(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        AssemblerOpInterfaceGraphVisitorReschedulingReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), successor_block);
        if (*this).trace_scheduling {
            print_str(
                ostream::shl_i32(
                    print_str(cout.p(), c"CheckException: after Goto, predecessor_count=".as_ptr()),
                    Block::predecessor_count(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        V::invalid()
    }
}
