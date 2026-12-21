// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cfg.cc, src/torque/cfg.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseDefinitionLocation, OptionalMoveBaseTypePtr, OptionalTypeVector, eq_value_2, optional,
    optional_2,
};
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::swap_mut;
use crate::lib::vector::{TypeVector, vector};
use crate::src::torque::copies::lib::algorithm::remove_if;
use crate::src::torque::copies::lib::utility::swap;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, DefinitionLocation, DeleteRangeInstruction,
    GotoInstruction, Instruction, PeekInstruction, PokeInstruction, PrintErrorInstruction,
};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{Type, lower_type, print_type};
use crate::src::torque::utils::{
    BottomOffset, Stack, StackRange, Worklist, print_comma_separated_list_type_vector, report_error_with_arg,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub cfg: Ptr<ControlFlowGraph>,
    pub instructions: vector<Instruction, allocator<Instruction>>,
    pub input_types: optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>,
    pub input_definitions: optional<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    pub id: usize,
    pub is_deferred: bool,
}

impl Block {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.input_definitions.destroy();
        self.input_types.destroy();
        self.instructions.destroy_4();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        cfg: Ptr<ControlFlowGraph>,
        id: usize,
        input_types: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
        is_deferred: bool,
    ) {
        self.m().cfg = cfg;
        self.m().instructions = vector::<Instruction, allocator<Instruction>>::new();

        self.input_types.construct_move_optional_move(input_types);

        self.m().input_definitions = optional::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::new();
        self.m().id = id;
        self.m().is_deferred = is_deferred;
    }

    #[inline]
    pub unsafe fn add(&self, instruction: Ptr<Instruction>) {
        rt::dcheck!(!self.is_complete());
        self.instructions.push_back_move_5(instruction);
    }

    #[inline]
    pub unsafe fn has_input_types(&self) -> bool { !eq_value_2(self.input_types.p(), NULLOPT) }

    #[inline]
    pub unsafe fn input_types(&self) -> Ptr<Stack<Ptr<Type>>> { self.input_types.deref() }

    #[inline]
    pub unsafe fn retype(&self) {
        rt::scoped!(Stack<Ptr<Type>>, current_stack = Stack::<Ptr<Type>>::new_copy(self.input_types()));
        let range: Ptr<vector<Instruction, allocator<Instruction>>> = self.instructions_mut();
        for instruction in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            rt::ok!(instruction.type_instruction(current_stack.p(), self.cfg));
        }
    }

    #[inline]
    pub unsafe fn instructions_mut(&self) -> Ptr<vector<Instruction, allocator<Instruction>>> { self.instructions.p() }

    #[inline]
    pub unsafe fn instructions(&self) -> Ptr<vector<Instruction, allocator<Instruction>>> { self.instructions.p() }

    #[inline]
    pub unsafe fn is_complete(&self) -> bool {
        !self.instructions.empty() && rt::ok!(self.instructions.back().arrow().dyn_is_block_terminator())
    }

    #[inline]
    pub unsafe fn id(&self) -> usize { self.id }

    #[inline]
    pub unsafe fn is_deferred(&self) -> bool { self.is_deferred }

    #[inline]
    pub unsafe fn merge_input_definitions(
        &self,
        input_definitions: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        if !self.input_definitions.to_bool() {
            self.input_definitions.assign_value(input_definitions);
            if !worklist.is_null() {
                worklist.enqueue(self.p());
            }
            return;
        }
        // DCHECK_EQ(input_definitions->Size(), input_definitions.Size());
        let mut changed = false;
        let i = BottomOffset { offset: 0 };
        while i.lt(input_definitions.above_top()) {
            'next: {
                let current: Ptr<DefinitionLocation> = self.input_definitions.arrow_mut_2().peek(i);
                let input: Ptr<DefinitionLocation> = input_definitions.peek(i);
                if (*current).eq(input) {
                    break 'next;
                }
                if (*current).eq(Ptr::to(&mut DefinitionLocation::phi(self.p(), i.offset))) {
                    break 'next;
                }
                self.input_definitions.arrow_mut_2().poke(i, DefinitionLocation::phi(self.p(), i.offset));
                changed = true;
            }
            i.inc();
        }
        if changed && !worklist.is_null() {
            worklist.enqueue(self.p());
        }
    }

    #[inline]
    pub unsafe fn has_input_definitions(&self) -> bool { !eq_value_2(self.input_definitions.p(), NULLOPT) }

    #[inline]
    // DCHECK(has_input_definitions());
    pub unsafe fn input_definitions(&self) -> Ptr<Stack<DefinitionLocation>> { self.input_definitions.deref() }

    #[inline]
    pub unsafe fn is_dead(&self) -> bool { !self.has_input_definitions() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowGraph {
    pub blocks: list<Block, allocator<Block>>,
    pub start: Ptr<Block>,
    pub placed_blocks: vector<Ptr<Block>, allocator<Ptr<Block>>>,
    pub end: optional_2<Ptr<Block>>,
    pub return_type: OptionalTypeVector,
    pub next_block_id: usize,
}

impl ControlFlowGraph {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.blocks.construct_move(other.blocks.p());
        self.m().start = other.start;
        self.m().placed_blocks = vector::new_move(other.placed_blocks.p());
        self.m().end = other.end;
        self.return_type.construct_move_optional_move(other.return_type.p());
        self.m().next_block_id = other.next_block_id;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.blocks.assign_move(other.blocks.p());
        self.m().start = other.start;
        self.placed_blocks.assign_move_move_2(other.placed_blocks.p());
        self.m().end = other.end;
        self.return_type.assign_move(other.return_type.p());
        self.m().next_block_id = other.next_block_id;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.return_type.destroy_3();
        self.placed_blocks.destroy_3();
        self.blocks.destroy_block();
    }

    #[inline]
    pub unsafe fn construct(&self, input_types: Ptr<Stack<Ptr<Type>>>) {
        self.blocks.construct();

        self.m().placed_blocks = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new();

        self.m().end = optional_2::<Ptr<Block>>::new();
        self.m().return_type = OptionalTypeVector::new();

        self.m().next_block_id = 0;
        self.m().start = self.new_block(Ptr::to(&mut rt::scoped(optional::from_value_stack(input_types)).0), false);
        self.place_block(self.start);
    }

    #[inline]
    pub unsafe fn new_block(
        &self,
        input_types: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
        mut is_deferred: bool,
    ) -> Ptr<Block> {
        self.blocks.emplace_back_usize(
            Ptr::to(&mut { self.p() }),
            Ptr::to(&mut {
                let v = self.next_block_id;
                self.m().next_block_id = v.wrapping_add(1);
                v
            }),
            input_types,
            is_deferred.p(),
        );
        self.blocks.back_mut()
    }

    #[inline]
    pub unsafe fn place_block(&self, block: Ptr<Block>) { self.placed_blocks.push_back_copy_4(block); }

    #[inline]
    pub unsafe fn unplace_block_if(&self, predicate: Ptr<OptimizeCfgClosure>) {
        let new_end: __wrap_iter<Ptr<Ptr<Block>>> =
            remove_if(self.placed_blocks.begin_mut(), self.placed_blocks.end_mut(), *predicate);
        self.placed_blocks
            .erase_wrap_iter_block(__wrap_iter::from_ptr(new_end), __wrap_iter::from_ptr(self.placed_blocks.end_mut()));
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<Block> { self.start }

    #[inline]
    pub unsafe fn end(&self) -> optional_2<Ptr<Block>> { self.end }

    #[inline]
    pub unsafe fn set_end(&self, end: Ptr<Block>) { self.m().end = optional_2::from_value_2(end); }

    #[inline]
    pub unsafe fn set_return_type(&self, t: Ptr<TypeVector>) {
        if !self.return_type.to_bool() {
            self.return_type.assign_value(t);
            return;
        }
        if !eq(t, self.return_type.deref_mut()) {
            rt::local!(message, stringstream);
            message.construct();
            let _message = rt::guard(message);
            print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"expected return type ".p());
            rt::ok!(print_comma_separated_list_type_vector(
                message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                self.return_type.deref_mut()
            ));
            print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" instead of ".p());
            rt::ok!(print_comma_separated_list_type_vector(
                message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                t
            ));
            {
                rt::temp!(t_2, string);
                {
                    report_error_with_arg::<string, string>({
                        message.str(t_2.p());
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn blocks(&self) -> Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> { self.placed_blocks.p() }

    #[inline]
    pub unsafe fn number_of_block_ids(&self) -> usize { self.next_block_id }

    #[inline]
    pub unsafe fn parameter_count(&self) -> usize {
        if !self.start.is_null() { self.start.input_types().size() } else { 0 }
    }
}

impl rt::Destroy for ControlFlowGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlFlowGraph) { ControlFlowGraph::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler {
    pub current_stack: Stack<Ptr<Type>>,
    pub cfg: ControlFlowGraph,
    pub current_block: Ptr<Block>,
}

impl CfgAssembler {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().current_stack = Stack::new_move(other.current_stack.p());
        self.cfg.construct_move(other.cfg.p());
        self.m().current_block = other.current_block;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.current_stack.assign_move(other.current_stack.p());
        self.cfg.assign_move(other.cfg.p());
        self.m().current_block = other.current_block;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.cfg.destroy();
        self.current_stack.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, input_types: Ptr<Stack<Ptr<Type>>>) {
        self.m().current_stack = Stack::new_move(input_types);

        self.cfg.construct(Ptr::to(&mut rt::scoped(Stack::new_copy(self.current_stack.p())).0));

        self.m().current_block = self.cfg.start();
    }

    #[inline]
    pub unsafe fn result(&self) -> Ptr<ControlFlowGraph> {
        if !rt::ok!(self.current_block_is_complete()) {
            self.cfg.set_end(self.current_block);
        }
        self.optimize_cfg();
        // DCHECK(CfgIsComplete());
        rt::ok!(self.compute_input_definitions());
        self.cfg.p()
    }

    #[inline]
    pub unsafe fn new_block(
        &self,
        input_types: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
        is_deferred: bool,
    ) -> Ptr<Block> {
        rt::temp!(t, optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>);
        self.cfg.new_block(
            {
                t.p().construct_move_optional_move(input_types);
                t.live()
            },
            is_deferred,
        )
    }

    #[inline]
    pub unsafe fn current_block_is_complete(&self) -> bool { rt::ok!(self.current_block.is_complete()) }

    #[inline]
    pub unsafe fn emit(&self, instruction: Ptr<Instruction>) {
        rt::ok!(instruction.type_instruction(self.current_stack.p(), self.cfg.p()));
        (*self.current_block).add(Ptr::to(&mut rt::scoped(Instruction::new_copy(instruction)).0));
    }

    #[inline]
    pub unsafe fn current_stack(&self) -> Ptr<Stack<Ptr<Type>>> { self.current_stack.p() }

    #[inline]
    pub unsafe fn top_range(&self, slot_count: usize) -> StackRange { self.current_stack().top_range(slot_count) }
}

impl rt::Destroy for CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssembler) { CfgAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssemblerScopedTemporaryBlock {
    pub assembler: Ptr<CfgAssembler>,
    pub saved_stack: Stack<Ptr<Type>>,
    pub saved_block: Ptr<Block>,
}

impl CfgAssemblerScopedTemporaryBlock {
    #[inline]
    pub unsafe fn construct(&self, assembler: Ptr<CfgAssembler>, block: Ptr<Block>) {
        self.m().assembler = assembler;
        self.m().saved_stack = Stack::<Ptr<Type>>::new();

        self.m().saved_block = block;
        self.saved_stack.assign(block.input_types());
        rt::dcheck!(!assembler.current_block_is_complete());
        swap_mut(self.saved_block.p(), assembler.current_block.p());
        swap(self.saved_stack.p(), assembler.current_stack.p());
        assembler.cfg.place_block(block);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.assembler.current_block_is_complete());
        swap_mut(self.saved_block.p(), self.assembler.current_block.p());
        swap(self.saved_stack.p(), self.assembler.current_stack.p());
        self.saved_stack.destroy();
    }
}

impl rt::Destroy for CfgAssemblerScopedTemporaryBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssemblerScopedTemporaryBlock) { CfgAssemblerScopedTemporaryBlock::destroy(&*this) }
}

impl Block {
    pub unsafe fn set_input_types(&self, input_types: Ptr<Stack<Ptr<Type>>>) {
        if !self.input_types.to_bool() {
            self.input_types.assign_value(input_types);
            return;
        } else if (*self.input_types.deref_mut()).eq(input_types) {
            return;
        }
        // DCHECK_EQ(input_types.Size(), input_types->Size());
        rt::scoped!(Stack<Ptr<Type>>, merged_types = Stack::<Ptr<Type>>::new());
        let mut widened = false;
        let mut c2_iterator: Ptr<Ptr<Type>> = input_types.begin();
        let range: Ptr<Stack<Ptr<Type>>> = self.input_types.deref_mut();
        for c1 in rt::values(range.begin_mut(), range.end_mut()) {
            let merged_type: Ptr<Type> = rt::ok!(TypeOracle::get_union_type_type(c1, *c2_iterator));
            c2_iterator = c2_iterator.add(1);
            if !merged_type.dyn_is_subtype_of(c1) {
                widened = true;
            }
            merged_types.push(merged_type);
        }
        if merged_types.size() == self.input_types.arrow_mut_2().size() {
            if widened {
                self.input_types.assign_value(merged_types.p());
                rt::ok!(self.retype());
            }
            return;
        }
        rt::local!(error, stringstream);
        error.construct();
        let _error = rt::guard(error);
        print_str(
            error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            c"incompatible types at branch:\n".p(),
        );
        let mut i = self.input_types.arrow_mut_2().size().max(input_types.size()).wrapping_sub(1) as isize;
        while i >= 0 {
            let mut left: optional_2<Ptr<Type>> = optional_2::<Ptr<Type>>::new();
            let mut right: optional_2<Ptr<Type>> = optional_2::<Ptr<Type>>::new();
            if (i as usize) < input_types.size() {
                left = optional_2::from_value_2(*input_types.peek(BottomOffset { offset: i as usize }));
            }
            if (i as usize) < self.input_types.arrow_mut_2().size() {
                right =
                    optional_2::from_value_2(*self.input_types.arrow_mut_2().peek(BottomOffset { offset: i as usize }));
            }
            if left.to_bool() && right.to_bool() && *left.deref_mut() == *right.deref_mut() {
                print_str(
                    rt::ok!(print_type(
                        error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        *left.deref_mut()
                    )),
                    c"\n".p(),
                );
            } else {
                if left.to_bool() {
                    rt::ok!(print_type(
                        error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        *left.deref_mut()
                    ));
                } else {
                    print_str(error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"/*missing*/".p());
                }
                print_str(error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"   =>   ".p());
                if right.to_bool() {
                    rt::ok!(print_type(
                        error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        *right.deref_mut()
                    ));
                } else {
                    print_str(error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"/*missing*/".p());
                }
                print_str(error.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            }
            i -= 1;
        }
        {
            rt::temp!(t, string);
            {
                report_error_with_arg::<string, string>({
                    error.str(t.p());
                    t.live()
                });
                return rt::nothing();
            }
        }
    }
}

impl CfgAssembler {
    pub unsafe fn bind(&self, block: Ptr<Block>) {
        // DCHECK(current_block->is_complete());
        // DCHECK(block->instructions().empty());
        rt::dcheck!(block.has_input_types());
        self.m().current_block = block;
        self.current_stack.assign(block.input_types());
        self.cfg.place_block(block);
    }

    pub unsafe fn goto(&self, block: Ptr<Block>) {
        if block.has_input_types() {
            rt::ok!(self.drop_to(block.input_types().above_top()));
        }
        rt::ok!(self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(&mut rt::scoped(GotoInstruction::new(block)).0))).0
        )));
    }

    /// Goto block while keeping {preserved_slots} many slots on the top and
    /// deleting additional the slots below these to match the input type of the
    /// target block.
    /// Returns the StackRange of the preserved slots in the target block.
    pub unsafe fn goto_with_preserved_slots(&self, block: Ptr<Block>, preserved_slots: usize) -> StackRange {
        rt::dcheck!(block.has_input_types());
        // DCHECK_GE(current_stack().Size(), block->input_types().Size());
        rt::ok!(
            self.emit(Ptr::to(
                &mut rt::scoped(Instruction::new(Ptr::to(
                    &mut rt::scoped(DeleteRangeInstruction::new(StackRange::new(
                        block.input_types().above_top().sub(preserved_slots),
                        self.current_stack().above_top().sub(preserved_slots)
                    )))
                    .0
                )))
                .0
            ))
        );
        let preserved_slot_range: StackRange = self.top_range(preserved_slots);
        rt::ok!(self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(&mut rt::scoped(GotoInstruction::new(block)).0))).0
        )));
        preserved_slot_range
    }

    /// The condition must be of type bool and on the top of stack. It is removed
    /// from the stack before branching.
    pub unsafe fn branch(&self, if_true: Ptr<Block>, if_false: Ptr<Block>) {
        rt::ok!(self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(&mut rt::scoped(BranchInstruction::new(if_true, if_false)).0))).0
        )));
    }

    /// Delete the specified range of slots, moving upper slots to fill the gap.
    pub unsafe fn delete_range(&self, range: StackRange) {
        // DCHECK_LE(range.end(), current_stack.above_top());
        if range.size() == 0 {
            return;
        }
        rt::ok!(self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(&mut rt::scoped(DeleteRangeInstruction::new(range)).0))).0
        )));
    }

    pub unsafe fn drop_to(&self, new_level: BottomOffset) {
        rt::ok!(self.delete_range(StackRange::new(new_level, self.current_stack().above_top())));
    }

    pub unsafe fn peek(&self, range: StackRange, type_: optional_2<Ptr<Type>>) -> StackRange {
        rt::scoped!(TypeVector, lowered_types = TypeVector::new());
        if type_.to_bool() {
            {
                rt::temp!(t, TypeVector);
                lowered_types.assign_move_move_2({
                    rt::ok!(lower_type(t.p(), *type_.deref_mut()));
                    t.live()
                });
            }
            // DCHECK_EQ(lowered_types.size(), range.Size());
        }
        for i in 0..range.size() {
            rt::ok!(
                self.emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(PeekInstruction::new(
                            range.begin().add(i),
                            if type_.to_bool() {
                                optional_2::from_value_2(*lowered_types.index_mut(i))
                            } else {
                                optional_2::<Ptr<Type>>::new()
                            }
                        ))
                        .0
                    )))
                    .0
                ))
            );
        }
        self.top_range(range.size())
    }

    pub unsafe fn poke(&self, destination: StackRange, origin: StackRange, type_: optional_2<Ptr<Type>>) {
        rt::dcheck!(destination.size() == origin.size());
        // DCHECK_LE(destination.end(), origin.begin());
        // DCHECK_EQ(origin.end(), current_stack().above_top());
        rt::scoped!(TypeVector, lowered_types = TypeVector::new());
        if type_.to_bool() {
            {
                rt::temp!(t, TypeVector);
                lowered_types.assign_move_move_2({
                    rt::ok!(lower_type(t.p(), *type_.deref_mut()));
                    t.live()
                });
            }
            // DCHECK_EQ(lowered_types.size(), origin.Size());
        }
        let mut i = origin.size().wrapping_sub(1) as isize;
        while i >= 0 {
            rt::ok!(
                self.emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(PokeInstruction::new(
                            destination.begin().add(i as usize),
                            if type_.to_bool() {
                                optional_2::from_value_2(*lowered_types.index_mut(i as usize))
                            } else {
                                optional_2::<Ptr<Type>>::new()
                            }
                        ))
                        .0
                    )))
                    .0
                ))
            );
            i -= 1;
        }
    }

    pub unsafe fn print(&self, s: Ptr<string>) {
        self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(
                &mut rt::scoped(PrintErrorInstruction::new(Ptr::to(&mut rt::scoped(string::new_move(s)).0))).0,
            )))
            .0,
        ));
    }

    pub unsafe fn assertion_failure(&self, message: Ptr<string>) {
        self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::AssertionFailure,
                    Ptr::to(&mut rt::scoped(string::new_move(message)).0),
                ))
                .0,
            )))
            .0,
        ));
    }

    pub unsafe fn unreachable(&self) {
        self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::Unreachable,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                    ),
                ))
                .0,
            )))
            .0,
        ));
    }

    pub unsafe fn debug_break(&self) {
        self.emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::DebugBreak,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                    ),
                ))
                .0,
            )))
            .0,
        ));
    }
}

pub unsafe fn count_block_predecessors(ret: Ptr<vector<usize, allocator<usize>>>, cfg: Ptr<ControlFlowGraph>) {
    *ret.m() = vector::<usize, allocator<usize>>::with_n_and_value_usize(cfg.number_of_block_ids(), Ptr::to(&mut 0));
    let _count = rt::guard(ret);
    *ret.index_mut(cfg.start().id()).m() = 1;
    let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = cfg.blocks();
    let begin: __wrap_iter<Ptr<Ptr<Block>>> = range.begin();
    let end: __wrap_iter<Ptr<Ptr<Block>>> = range.end();
    while !eq_wrap_iter(begin, end) {
        {
            let block = *begin.deref();
            rt::scoped!(
                vector<Ptr<Block>, allocator<Ptr<Block>>>,
                successors = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new()
            );
            let range_2: Ptr<vector<Instruction, allocator<Instruction>>> = block.instructions();
            for instruction in rt::each(range_2.begin().__i, range_2.end().__i) {
                instruction.arrow().dyn_append_successor_blocks(successors.p());
            }
            for successor in rt::values(successors.begin_mut().__i, successors.end_mut().__i) {
                // DCHECK_LT(successor->id(), count.size());
                let p = ret.index_mut(successor.id());
                *p.m() = (*p).wrapping_add(1);
            }
        }
        begin.inc();
    }
    core::mem::forget(_count);
}

impl CfgAssembler {
    pub unsafe fn optimize_cfg(&self) {
        rt::local!(predecessor_count, vector<usize, allocator<usize>>);
        count_block_predecessors(predecessor_count, self.cfg.p());
        let _predecessor_count = rt::guard(predecessor_count);
        let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        for block in rt::values(range.begin().__i, range.end().__i) {
            if self.cfg.end().to_bool() && *(*Ptr::to(&mut self.cfg.end())).deref_move() == block {
                continue;
            }
            if *predecessor_count.index_mut(block.id()) == 0 {
                continue;
            }
            while !block.instructions_mut().empty() {
                let instruction: Ptr<Instruction> = block.instructions_mut().back_mut();
                if !instruction.is() {
                    break;
                }
                let destination = (*instruction).cast::<GotoInstruction>().destination;
                if destination == block {
                    break;
                }
                if self.cfg.end().to_bool() && *(*Ptr::to(&mut self.cfg.end())).deref_move() == destination {
                    break;
                }
                // DCHECK_GT(predecessor_count[destination->id()], 0);
                if *predecessor_count.index_mut(destination.id()) != 1 {
                    break;
                }
                // DCHECK_GT(destination->instructions().size(), 0);
                block.instructions_mut().pop_back_2();
                block.instructions_mut().insert_copy_with_last_wrap_iter_ptr_3(
                    __wrap_iter::<Ptr<Instruction>>::from_ptr(block.instructions_mut().end_mut()),
                    destination.instructions_mut().begin_mut(),
                    destination.instructions_mut().end_mut(),
                );
                let p = predecessor_count.index_mut(destination.id());
                *p.m() = (*p).wrapping_sub(1);
                // DCHECK_EQ(predecessor_count[destination->id()], 0);
            }
        }
        self.cfg.unplace_block_if(Ptr::to(&mut OptimizeCfgClosure { predecessor_count }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeCfgClosure {
    pub predecessor_count: Ptr<vector<usize, allocator<usize>>>,
}

impl OptimizeCfgClosure {
    #[inline]
    pub unsafe fn call(&self, b: Ptr<Block>) -> bool { *self.predecessor_count.index_mut(b.id()) == 0 }
}

impl CfgAssembler {
    pub unsafe fn compute_input_definitions(&self) {
        rt::scoped!(Worklist, worklist = Worklist::new());
        // Setup start block.
        rt::scoped!(Stack<DefinitionLocation>, parameter_defs = Stack::<DefinitionLocation>::new());
        let mut i: usize = 0;
        while i < self.cfg.parameter_count() {
            parameter_defs.push(DefinitionLocation::parameter(i));
            i += 1;
        }
        self.cfg.start().merge_input_definitions(parameter_defs.p(), worklist.p());
        // Run fixpoint algorithm.
        while !worklist.is_empty() {
            let block: Ptr<Block> = worklist.dequeue();
            rt::scoped!(
                Stack<DefinitionLocation>,
                definitions = Stack::<DefinitionLocation>::new_copy(block.input_definitions())
            );
            // Propagate through block's instructions.
            let range: Ptr<vector<Instruction, allocator<Instruction>>> = block.instructions_mut();
            for instruction in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                rt::ok!(instruction.recompute_definition_locations(definitions.p(), worklist.p()));
            }
        }
        let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        // DCHECK_IMPLIES(!block->is_dead(), block->input_definitions().Size() == block->input_types().Size());
        for block in rt::values(range.begin().__i, range.end().__i) {}
    }
}
