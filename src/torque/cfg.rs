// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cfg.cc, src/torque/cfg.h

use crate::include::v8_maybe::{AssignMove, Destroy};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseDefinitionLocation, OptionalMoveBaseTypePtr, OptionalTypeVector, eq_x, optional,
    optional_2,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::{swap_mut, swap_mut_4};
use crate::lib::vector::{TypeVector, vector};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::torque::copies::lib::algorithm::remove_if;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, DefinitionLocation, DeleteRangeInstruction,
    GotoInstruction, Instruction, InstructionBase, PeekInstruction, PokeInstruction, PrintErrorInstruction,
};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{Type, lower_type, print_type};
use crate::src::torque::utils::{
    BottomOffset, Stack, StackRange, Worklist, print_comma_separated_list_type_vector, report_error,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub cfg: *mut ControlFlowGraph,
    pub instructions: vector<Instruction, allocator<Instruction>>,
    pub input_types: optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
    pub input_definitions: optional_2<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>,
    pub id: usize,
    pub is_deferred: bool,
}

impl Block {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::destroy(
            &raw mut (*this).input_definitions,
        );
        optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::destroy(&raw mut (*this).input_types);
        vector::<Instruction, allocator<Instruction>>::destroy_4(&raw mut (*this).instructions);
    }
}

rt::forward!(Block as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Block {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cfg: *mut ControlFlowGraph,
        id: usize,
        input_types: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
        is_deferred: bool,
    ) {
        (*this).cfg = cfg;
        (*this).instructions = vector::<Instruction, allocator<Instruction>>::new();

        optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::construct_move_optional_move(
            &raw mut (*this).input_types,
            input_types,
        );

        (*this).input_definitions = optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::new();
        (*this).id = id;
        (*this).is_deferred = is_deferred;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, instruction: *mut Instruction) {
        vector::<Instruction, allocator<Instruction>>::push_back_instruction(
            &raw mut (*this).instructions,
            instruction,
        );
    }

    #[inline]
    pub unsafe fn has_input_types(this: *const Self) -> bool {
        !eq_x::<optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>>(&raw const (*this).input_types, NULLOPT)
    }

    #[inline]
    pub unsafe fn input_types(this: *const Self) -> *const Stack<*const Type> {
        optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::deref(&raw const (*this).input_types)
    }

    #[inline]
    pub unsafe fn retype(this: *mut Self) {
        rt::scoped!(Stack<*const Type>, current_stack = Stack::<*const Type>::new_copy(Self::input_types(this)));
        let range: *mut vector<Instruction, allocator<Instruction>> = Self::instructions_mut(this);
        for instruction in rt::each(
            vector::<Instruction, allocator<Instruction>>::begin_mut(range).__i,
            vector::<Instruction, allocator<Instruction>>::end_mut(range).__i,
        ) {
            rt::ok!(Instruction::type_instruction(instruction, &raw mut current_stack, (*this).cfg));
        }
    }

    #[inline]
    pub unsafe fn instructions_mut(this: *mut Self) -> *mut vector<Instruction, allocator<Instruction>> {
        &raw mut (*this).instructions
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> *const vector<Instruction, allocator<Instruction>> {
        &raw const (*this).instructions
    }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool {
        !vector::<Instruction, allocator<Instruction>>::empty(&raw const (*this).instructions)
            && rt::ok!(InstructionBase::dyn_is_block_terminator(Instruction::arrow(vector::<
                Instruction,
                allocator<Instruction>,
            >::back(
                &raw const (*this).instructions
            ))))
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id }

    #[inline]
    pub unsafe fn is_deferred(this: *const Self) -> bool { (*this).is_deferred }

    #[inline]
    pub unsafe fn merge_input_definitions(
        this: *mut Self,
        input_definitions: *const Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        if !optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::to_bool(
            &raw const (*this).input_definitions,
        ) {
            optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::assign_v_2::<
                *const Stack<DefinitionLocation>,
            >(&raw mut (*this).input_definitions, input_definitions);
            if !worklist.is_null() {
                Worklist::enqueue(worklist, this);
            }
            return;
        }
        let mut changed = false;
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<DefinitionLocation>::above_top(input_definitions)) {
            'next: {
                let current: *const DefinitionLocation = Stack::<DefinitionLocation>::peek(
                    optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::arrow_mut_2(
                        &raw mut (*this).input_definitions,
                    ),
                    i,
                );
                let input: *const DefinitionLocation = Stack::<DefinitionLocation>::peek(input_definitions, i);
                if DefinitionLocation::eq(current, input) {
                    break 'next;
                }
                if DefinitionLocation::eq(current, &DefinitionLocation::phi(this, i.offset)) {
                    break 'next;
                }
                Stack::<DefinitionLocation>::poke(
                    optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::arrow_mut_2(
                        &raw mut (*this).input_definitions,
                    ),
                    i,
                    DefinitionLocation::phi(this, i.offset),
                );
                changed = true;
            }
            BottomOffset::inc(&raw mut i);
        }
        if changed && !worklist.is_null() {
            Worklist::enqueue(worklist, this);
        }
    }

    #[inline]
    pub unsafe fn has_input_definitions(this: *const Self) -> bool {
        !eq_x::<optional_2<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>>(
            &raw const (*this).input_definitions,
            NULLOPT,
        )
    }

    #[inline]
    pub unsafe fn input_definitions(this: *const Self) -> *const Stack<DefinitionLocation> {
        optional_2::<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocation>::deref(
            &raw const (*this).input_definitions,
        )
    }

    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool { !Self::has_input_definitions(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowGraph {
    pub blocks: list<Block, allocator<Block>>,
    pub start: *mut Block,
    pub placed_blocks: vector<*mut Block, allocator<*mut Block>>,
    pub end: optional<*mut Block>,
    pub return_type: OptionalTypeVector,
    pub next_block_id: usize,
}

impl ControlFlowGraph {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        list::<Block, allocator<Block>>::construct_move(&raw mut (*this).blocks, &raw mut (*other).blocks);
        (*this).start = (*other).start;
        (*this).placed_blocks = vector::<*mut Block, allocator<*mut Block>>::new_move(&raw mut (*other).placed_blocks);
        (*this).end = (*other).end;
        OptionalTypeVector::construct_move_optional_move(&raw mut (*this).return_type, &raw mut (*other).return_type);
        (*this).next_block_id = (*other).next_block_id;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        list::<Block, allocator<Block>>::assign_move(&raw mut (*this).blocks, &raw mut (*other).blocks);
        (*this).start = (*other).start;
        vector::<*mut Block, allocator<*mut Block>>::assign_move_move_2(
            &raw mut (*this).placed_blocks,
            &raw mut (*other).placed_blocks,
        );
        (*this).end = (*other).end;
        OptionalTypeVector::assign_move_type_vector(&raw mut (*this).return_type, &raw mut (*other).return_type);
        (*this).next_block_id = (*other).next_block_id;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalTypeVector::destroy_3(&raw mut (*this).return_type);
        vector::<*mut Block, allocator<*mut Block>>::destroy_3(&raw mut (*this).placed_blocks);
        list::<Block, allocator<Block>>::destroy_block(&raw mut (*this).blocks);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, input_types: *mut Stack<*const Type>) {
        list::<Block, allocator<Block>>::construct(&raw mut (*this).blocks);

        (*this).placed_blocks = vector::<*mut Block, allocator<*mut Block>>::new();

        (*this).end = optional::<*mut Block>::new_2();
        (*this).return_type = OptionalTypeVector::new();

        (*this).next_block_id = 0;
        (*this).start = Self::new_block(
            this,
            &mut rt::scoped(optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::from_v(input_types)).0,
            false,
        );
        Self::place_block(this, (*this).start);
    }

    #[inline]
    pub unsafe fn new_block(
        this: *mut Self,
        input_types: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
        mut is_deferred: bool,
    ) -> *mut Block {
        list::<Block, allocator<Block>>::emplace_back_control_flow_graph(
            &raw mut (*this).blocks,
            &mut { this },
            &mut {
                let v = (*this).next_block_id;
                (*this).next_block_id = v.wrapping_add(1);
                v
            },
            input_types,
            &raw mut is_deferred,
        );
        list::<Block, allocator<Block>>::back_mut(&raw mut (*this).blocks)
    }

    #[inline]
    pub unsafe fn place_block(this: *mut Self, block: *mut Block) {
        vector::<*mut Block, allocator<*mut Block>>::push_back_copy_5(&raw mut (*this).placed_blocks, block);
    }

    #[inline]
    pub unsafe fn unplace_block_if(this: *mut Self, predicate: *mut OptimizeCfgClosure) {
        let new_end: __wrap_iter<*mut *mut Block> = remove_if(
            vector::<*mut Block, allocator<*mut Block>>::begin_mut(&raw mut (*this).placed_blocks),
            vector::<*mut Block, allocator<*mut Block>>::end_mut(&raw mut (*this).placed_blocks),
            *predicate,
        );
        vector::<*mut Block, allocator<*mut Block>>::erase_wrap_iter_block(
            &raw mut (*this).placed_blocks,
            __wrap_iter::<*const *mut Block>::from_ptr(new_end),
            __wrap_iter::<*const *mut Block>::from_ptr(vector::<*mut Block, allocator<*mut Block>>::end_mut(
                &raw mut (*this).placed_blocks,
            )),
        );
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Block { (*this).start }

    #[inline]
    pub unsafe fn end(this: *const Self) -> optional<*mut Block> { (*this).end }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *mut Block) { (*this).end = optional::<*mut Block>::from_v_ref(end); }

    #[inline]
    pub unsafe fn set_return_type(this: *mut Self, t: *mut TypeVector) {
        if !OptionalTypeVector::to_bool(&raw const (*this).return_type) {
            OptionalTypeVector::assign_v_type_vector(&raw mut (*this).return_type, t);
            return;
        }
        if !eq(t, OptionalTypeVector::deref_mut(&raw mut (*this).return_type)) {
            rt::local!(message, stringstream);
            stringstream::construct(message);
            let _message = rt::guard(message);
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"expected return type ".as_ptr(),
            );
            rt::ok!(print_comma_separated_list_type_vector(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                OptionalTypeVector::deref_mut(&raw mut (*this).return_type)
            ));
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c" instead of ".as_ptr(),
            );
            rt::ok!(print_comma_separated_list_type_vector(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                t
            ));
            {
                rt::temp!(t_2, string);
                {
                    report_error::<*mut string, string>({
                        stringstream::str(t_2.p(), message);
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn blocks(this: *const Self) -> *const vector<*mut Block, allocator<*mut Block>> {
        &raw const (*this).placed_blocks
    }

    #[inline]
    pub unsafe fn number_of_block_ids(this: *const Self) -> usize { (*this).next_block_id }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize {
        if !(*this).start.is_null() { Stack::<*const Type>::size(Block::input_types((*this).start)) } else { 0 }
    }
}

impl rt::Destroy for ControlFlowGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlFlowGraph) { ControlFlowGraph::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler {
    pub current_stack: Stack<*const Type>,
    pub cfg: ControlFlowGraph,
    pub current_block: *mut Block,
}

impl CfgAssembler {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).current_stack = Stack::<*const Type>::new_move(&raw mut (*other).current_stack);
        ControlFlowGraph::construct_move(&raw mut (*this).cfg, &raw mut (*other).cfg);
        (*this).current_block = (*other).current_block;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Stack::<*const Type>::assign_move(&raw mut (*this).current_stack, &raw mut (*other).current_stack);
        ControlFlowGraph::assign_move(&raw mut (*this).cfg, &raw mut (*other).cfg);
        (*this).current_block = (*other).current_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ControlFlowGraph::destroy(&raw mut (*this).cfg);
        Stack::<*const Type>::destroy(&raw mut (*this).current_stack);
    }
}

rt::forward!(CfgAssembler as ConstructMove<*mut CfgAssembler, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(CfgAssembler as AssignMove<*mut CfgAssembler, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(CfgAssembler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CfgAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_types: *mut Stack<*const Type>) {
        (*this).current_stack = Stack::<*const Type>::new_move(input_types);

        ControlFlowGraph::construct(
            &raw mut (*this).cfg,
            &mut rt::scoped(Stack::<*const Type>::new_copy(&raw const (*this).current_stack)).0,
        );

        (*this).current_block = ControlFlowGraph::start(&raw const (*this).cfg);
    }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> *const ControlFlowGraph {
        if !rt::ok!(Self::current_block_is_complete(this)) {
            ControlFlowGraph::set_end(&raw mut (*this).cfg, (*this).current_block);
        }
        Self::optimize_cfg(this);
        rt::ok!(Self::compute_input_definitions(this));
        &raw const (*this).cfg
    }

    #[inline]
    pub unsafe fn new_block(
        this: *mut Self,
        input_types: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
        is_deferred: bool,
    ) -> *mut Block {
        rt::temp!(t, optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>);
        ControlFlowGraph::new_block(
            &raw mut (*this).cfg,
            {
                optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::construct_move_optional_move(
                    t.p(),
                    input_types,
                );
                t.live()
            },
            is_deferred,
        )
    }

    #[inline]
    pub unsafe fn current_block_is_complete(this: *const Self) -> bool {
        rt::ok!(Block::is_complete((*this).current_block))
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, instruction: *mut Instruction) {
        rt::ok!(Instruction::type_instruction(instruction, &raw mut (*this).current_stack, &raw mut (*this).cfg));
        Block::add((*this).current_block, &mut rt::scoped(Instruction::new_copy(instruction)).0);
    }

    #[inline]
    pub unsafe fn current_stack(this: *const Self) -> *const Stack<*const Type> { &raw const (*this).current_stack }

    #[inline]
    pub unsafe fn top_range(this: *const Self, slot_count: usize) -> StackRange {
        Stack::<*const Type>::top_range(Self::current_stack(this), slot_count)
    }
}

impl rt::Destroy for CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssembler) { CfgAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssemblerScopedTemporaryBlock {
    pub assembler: *mut CfgAssembler,
    pub saved_stack: Stack<*const Type>,
    pub saved_block: *mut Block,
}

impl CfgAssemblerScopedTemporaryBlock {
    #[inline]
    pub unsafe fn construct(this: *mut Self, assembler: *mut CfgAssembler, block: *mut Block) {
        (*this).assembler = assembler;
        (*this).saved_stack = Stack::<*const Type>::new();

        (*this).saved_block = block;
        Stack::<*const Type>::assign(&raw mut (*this).saved_stack, Block::input_types(block));
        swap_mut::<*mut Block>(&raw mut (*this).saved_block, &raw mut (*assembler).current_block);
        swap_mut_4::<Stack<*const Type>, (), false, (), ()>(
            &raw mut (*this).saved_stack,
            &raw mut (*assembler).current_stack,
        );
        ControlFlowGraph::place_block(&raw mut (*assembler).cfg, block);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        swap_mut::<*mut Block>(&raw mut (*this).saved_block, &raw mut (*(*this).assembler).current_block);
        swap_mut_4::<Stack<*const Type>, (), false, (), ()>(
            &raw mut (*this).saved_stack,
            &raw mut (*(*this).assembler).current_stack,
        );
        Stack::<*const Type>::destroy(&raw mut (*this).saved_stack);
    }
}

impl rt::Destroy for CfgAssemblerScopedTemporaryBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssemblerScopedTemporaryBlock) { CfgAssemblerScopedTemporaryBlock::destroy(this) }
}

impl Block {
    pub unsafe fn set_input_types(this: *mut Self, input_types: *const Stack<*const Type>) {
        if !optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::to_bool(&raw const (*this).input_types) {
            optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::assign_v_2::<*const Stack<*const Type>>(
                &raw mut (*this).input_types,
                input_types,
            );
            return;
        } else if Stack::<*const Type>::eq(
            optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::deref_mut(&raw mut (*this).input_types),
            input_types,
        ) {
            return;
        }
        rt::scoped!(Stack<*const Type>, merged_types = Stack::<*const Type>::new());
        let mut widened = false;
        let mut c2_iterator: *const *const Type = Stack::<*const Type>::begin(input_types);
        let range: *mut Stack<*const Type> =
            optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::deref_mut(&raw mut (*this).input_types);
        for c1 in rt::values(Stack::<*const Type>::begin_mut(range), Stack::<*const Type>::end_mut(range)) {
            let merged_type: *const Type = rt::ok!(TypeOracle::get_union_type_type(c1, *c2_iterator));
            c2_iterator = c2_iterator.add(1);
            if !Type::dyn_is_subtype_of(merged_type, c1) {
                widened = true;
            }
            Stack::<*const Type>::push(&raw mut merged_types, merged_type);
        }
        if Stack::<*const Type>::size(&raw const merged_types)
            == Stack::<*const Type>::size(optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::arrow_mut_2(
                &raw mut (*this).input_types,
            ))
        {
            if widened {
                optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::assign_v_ref_2(
                    &raw mut (*this).input_types,
                    &raw mut merged_types,
                );
                rt::ok!(Self::retype(this));
            }
            return;
        }
        rt::local!(error, stringstream);
        stringstream::construct(error);
        let _error = rt::guard(error);
        print_str(
            (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"incompatible types at branch:\n".as_ptr(),
        );
        let mut i = Stack::<*const Type>::size(optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::arrow_mut_2(
            &raw mut (*this).input_types,
        ))
        .max(Stack::<*const Type>::size(input_types))
        .wrapping_sub(1) as isize;
        while i >= 0 {
            let mut left: optional<*const Type> = optional::<*const Type>::new_2();
            let mut right: optional<*const Type> = optional::<*const Type>::new_2();
            if (i as usize) < Stack::<*const Type>::size(input_types) {
                left = optional::<*const Type>::from_v_2(*Stack::<*const Type>::peek(
                    input_types,
                    BottomOffset { offset: i as usize },
                ));
            }
            if (i as usize)
                < Stack::<*const Type>::size(optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::arrow_mut_2(
                    &raw mut (*this).input_types,
                ))
            {
                right = optional::<*const Type>::from_v_2(*Stack::<*const Type>::peek(
                    optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::arrow_mut_2(
                        &raw mut (*this).input_types,
                    ),
                    BottomOffset { offset: i as usize },
                ));
            }
            if left.to_bool()
                && right.to_bool()
                && *optional::<*const Type>::deref_mut(&raw mut left)
                    == *optional::<*const Type>::deref_mut(&raw mut right)
            {
                print_str(
                    rt::ok!(print_type(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *optional::<*const Type>::deref_mut(&raw mut left)
                    )),
                    c"\n".as_ptr(),
                );
            } else {
                if left.to_bool() {
                    rt::ok!(print_type(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *optional::<*const Type>::deref_mut(&raw mut left)
                    ));
                } else {
                    print_str(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                print_str(
                    (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"   =>   ".as_ptr(),
                );
                if right.to_bool() {
                    rt::ok!(print_type(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *optional::<*const Type>::deref_mut(&raw mut right)
                    ));
                } else {
                    print_str(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                print_str((error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"\n".as_ptr());
            }
            i -= 1;
        }
        {
            rt::temp!(t, string);
            {
                report_error::<*mut string, string>({
                    stringstream::str(t.p(), error);
                    t.live()
                });
                return rt::nothing();
            }
        }
    }
}

impl CfgAssembler {
    pub unsafe fn bind(this: *mut Self, block: *mut Block) {
        (*this).current_block = block;
        Stack::<*const Type>::assign(&raw mut (*this).current_stack, Block::input_types(block));
        ControlFlowGraph::place_block(&raw mut (*this).cfg, block);
    }

    pub unsafe fn goto(this: *mut Self, block: *mut Block) {
        if Block::has_input_types(block) {
            rt::ok!(Self::drop_to(this, Stack::<*const Type>::above_top(Block::input_types(block))));
        }
        rt::ok!(Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<GotoInstruction>(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
    }

    /// Goto block while keeping {preserved_slots} many slots on the top and
    /// deleting additional the slots below these to match the input type of the
    /// target block.
    /// Returns the StackRange of the preserved slots in the target block.
    pub unsafe fn goto_with_preserved_slots(this: *mut Self, block: *mut Block, preserved_slots: usize) -> StackRange {
        rt::ok!(Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<DeleteRangeInstruction>(
                &mut rt::scoped(DeleteRangeInstruction::new(StackRange::new(
                    Stack::<*const Type>::above_top(Block::input_types(block)).sub(preserved_slots),
                    Stack::<*const Type>::above_top(Self::current_stack(this)).sub(preserved_slots)
                )))
                .0
            ))
            .0
        ));
        let preserved_slot_range: StackRange = Self::top_range(this, preserved_slots);
        rt::ok!(Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<GotoInstruction>(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
        preserved_slot_range
    }

    /// The condition must be of type bool and on the top of stack. It is removed
    /// from the stack before branching.
    pub unsafe fn branch(this: *mut Self, if_true: *mut Block, if_false: *mut Block) {
        rt::ok!(Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<BranchInstruction>(
                &mut rt::scoped(BranchInstruction::new(if_true, if_false)).0
            ))
            .0
        ));
    }

    /// Delete the specified range of slots, moving upper slots to fill the gap.
    pub unsafe fn delete_range(this: *mut Self, range: StackRange) {
        if range.size() == 0 {
            return;
        }
        rt::ok!(Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<DeleteRangeInstruction>(
                &mut rt::scoped(DeleteRangeInstruction::new(range)).0
            ))
            .0
        ));
    }

    pub unsafe fn drop_to(this: *mut Self, new_level: BottomOffset) {
        rt::ok!(Self::delete_range(
            this,
            StackRange::new(new_level, Stack::<*const Type>::above_top(Self::current_stack(this)))
        ));
    }

    pub unsafe fn peek(this: *mut Self, range: StackRange, mut type_: optional<*const Type>) -> StackRange {
        rt::scoped!(TypeVector, lowered_types = TypeVector::new());
        if type_.to_bool() {
            {
                rt::temp!(t, TypeVector);
                TypeVector::assign_move_move_2(&raw mut lowered_types, {
                    rt::ok!(lower_type(t.p(), *optional::<*const Type>::deref_mut(&raw mut type_)));
                    t.live()
                });
            }
        }
        for i in 0..range.size() {
            rt::ok!(Self::emit(
                this,
                &mut rt::scoped(Instruction::new::<PeekInstruction>(
                    &mut rt::scoped(PeekInstruction::new(
                        range.begin().add(i),
                        if type_.to_bool() {
                            optional::<*const Type>::from_v_ref(*TypeVector::index_mut(&raw mut lowered_types, i))
                        } else {
                            optional::<*const Type>::new_2()
                        }
                    ))
                    .0
                ))
                .0
            ));
        }
        Self::top_range(this, range.size())
    }

    pub unsafe fn poke(this: *mut Self, destination: StackRange, origin: StackRange, mut type_: optional<*const Type>) {
        rt::scoped!(TypeVector, lowered_types = TypeVector::new());
        if type_.to_bool() {
            {
                rt::temp!(t, TypeVector);
                TypeVector::assign_move_move_2(&raw mut lowered_types, {
                    rt::ok!(lower_type(t.p(), *optional::<*const Type>::deref_mut(&raw mut type_)));
                    t.live()
                });
            }
        }
        let mut i = origin.size().wrapping_sub(1) as isize;
        while i >= 0 {
            rt::ok!(Self::emit(
                this,
                &mut rt::scoped(Instruction::new::<PokeInstruction>(
                    &mut rt::scoped(PokeInstruction::new(
                        destination.begin().add(i as usize),
                        if type_.to_bool() {
                            optional::<*const Type>::from_v_ref(*TypeVector::index_mut(
                                &raw mut lowered_types,
                                i as usize,
                            ))
                        } else {
                            optional::<*const Type>::new_2()
                        }
                    ))
                    .0
                ))
                .0
            ));
            i -= 1;
        }
    }

    pub unsafe fn print(this: *mut Self, s: *mut string) {
        Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<PrintErrorInstruction>(
                &mut rt::scoped(PrintErrorInstruction::new(&mut rt::scoped(string::new_move(s)).0)).0,
            ))
            .0,
        );
    }

    pub unsafe fn assertion_failure(this: *mut Self, message: *mut string) {
        Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<AbortInstruction>(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::AssertionFailure,
                    &mut rt::scoped(string::new_move(message)).0,
                ))
                .0,
            ))
            .0,
        );
    }

    pub unsafe fn unreachable(this: *mut Self) {
        Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<AbortInstruction>(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::Unreachable,
                    &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
                ))
                .0,
            ))
            .0,
        );
    }

    pub unsafe fn debug_break(this: *mut Self) {
        Self::emit(
            this,
            &mut rt::scoped(Instruction::new::<AbortInstruction>(
                &mut rt::scoped(AbortInstruction::new(
                    AbortInstructionKind::DebugBreak,
                    &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
                ))
                .0,
            ))
            .0,
        );
    }
}

pub unsafe fn count_block_predecessors(ret: *mut vector<usize, allocator<usize>>, cfg: *const ControlFlowGraph) {
    *ret = vector::<usize, allocator<usize>>::with_n_and_x_usize(ControlFlowGraph::number_of_block_ids(cfg), &0);
    let _count = rt::guard(ret);
    *vector::<usize, allocator<usize>>::index_mut(ret, Block::id(ControlFlowGraph::start(cfg))) = 1;
    let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks(cfg);
    let mut begin: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::begin(range);
    let end: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::end(range);
    while !eq_wrap_iter_wrap_iter::<*mut Block>(begin, end) {
        {
            let block = *begin.deref() as *const Block;
            rt::scoped!(
                vector<*mut Block, allocator<*mut Block>>,
                successors = vector::<*mut Block, allocator<*mut Block>>::new()
            );
            let range_2: *const vector<Instruction, allocator<Instruction>> = Block::instructions(block);
            for instruction in rt::each(
                vector::<Instruction, allocator<Instruction>>::begin(range_2).__i,
                vector::<Instruction, allocator<Instruction>>::end(range_2).__i,
            ) {
                InstructionBase::dyn_append_successor_blocks(Instruction::arrow(instruction), &raw mut successors);
            }
            for successor in rt::values(
                vector::<*mut Block, allocator<*mut Block>>::begin_mut(&raw mut successors).__i,
                vector::<*mut Block, allocator<*mut Block>>::end_mut(&raw mut successors).__i,
            ) {
                let p = vector::<usize, allocator<usize>>::index_mut(ret, Block::id(successor));
                *p = (*p).wrapping_add(1);
            }
        }
        __wrap_iter::<*const *mut Block>::inc(&raw mut begin);
    }
    core::mem::forget(_count);
}

impl CfgAssembler {
    pub unsafe fn optimize_cfg(this: *mut Self) {
        rt::local!(predecessor_count, vector<usize, allocator<usize>>);
        count_block_predecessors(predecessor_count, &raw const (*this).cfg);
        let _predecessor_count = rt::guard(predecessor_count);
        let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks(&raw const (*this).cfg);
        for block in rt::values(
            vector::<*mut Block, allocator<*mut Block>>::begin(range).__i,
            vector::<*mut Block, allocator<*mut Block>>::end(range).__i,
        ) {
            if ControlFlowGraph::end(&raw const (*this).cfg).to_bool()
                && *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end(&raw const (*this).cfg)) == block
            {
                continue;
            }
            if *vector::<usize, allocator<usize>>::index_mut(predecessor_count, Block::id(block)) == 0 {
                continue;
            }
            while !vector::<Instruction, allocator<Instruction>>::empty(Block::instructions_mut(block)) {
                let instruction =
                    vector::<Instruction, allocator<Instruction>>::back_mut(Block::instructions_mut(block))
                        as *const Instruction;
                if !Instruction::is(instruction) {
                    break;
                }
                let destination = (*Instruction::cast::<GotoInstruction>(instruction)).destination;
                if destination == block {
                    break;
                }
                if ControlFlowGraph::end(&raw const (*this).cfg).to_bool()
                    && *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end(&raw const (*this).cfg))
                        == destination
                {
                    break;
                }
                if *vector::<usize, allocator<usize>>::index_mut(predecessor_count, Block::id(destination)) != 1 {
                    break;
                }
                vector::<Instruction, allocator<Instruction>>::pop_back_2(Block::instructions_mut(block));
                vector::<Instruction, allocator<Instruction>>::insert_copy_with_last_wrap_iter_ptr_3(
                    Block::instructions_mut(block),
                    __wrap_iter::<*const Instruction>::from_ptr(
                        vector::<Instruction, allocator<Instruction>>::end_mut(Block::instructions_mut(block)),
                    ),
                    vector::<Instruction, allocator<Instruction>>::begin_mut(Block::instructions_mut(destination)),
                    vector::<Instruction, allocator<Instruction>>::end_mut(Block::instructions_mut(destination)),
                );
                let p = vector::<usize, allocator<usize>>::index_mut(predecessor_count, Block::id(destination));
                *p = (*p).wrapping_sub(1);
            }
        }
        ControlFlowGraph::unplace_block_if(&raw mut (*this).cfg, &mut OptimizeCfgClosure { predecessor_count });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeCfgClosure {
    pub predecessor_count: *mut vector<usize, allocator<usize>>,
}

impl OptimizeCfgClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, b: *mut Block) -> bool {
        *vector::<usize, allocator<usize>>::index_mut((*this).predecessor_count, Block::id(b)) == 0
    }
}

rt::forward!(OptimizeCfgClosure as CallWithSeed<*mut Block, bool, 0, 0>: call(this: *const Self, b: *mut Block) -> bool = Self::call);

impl CfgAssembler {
    pub unsafe fn compute_input_definitions(this: *mut Self) {
        rt::scoped!(Worklist, worklist = Worklist::new());
        // Setup start block.
        rt::scoped!(Stack<DefinitionLocation>, parameter_defs = Stack::<DefinitionLocation>::new());
        let mut i: usize = 0;
        while i < ControlFlowGraph::parameter_count(&raw const (*this).cfg) {
            Stack::<DefinitionLocation>::push(&raw mut parameter_defs, DefinitionLocation::parameter(i));
            i += 1;
        }
        Block::merge_input_definitions(
            ControlFlowGraph::start(&raw const (*this).cfg),
            &raw const parameter_defs,
            &raw mut worklist,
        );
        // Run fixpoint algorithm.
        while !Worklist::is_empty(&raw const worklist) {
            let block: *mut Block = Worklist::dequeue(&raw mut worklist);
            rt::scoped!(
                Stack<DefinitionLocation>,
                definitions = Stack::<DefinitionLocation>::new_copy(Block::input_definitions(block))
            );
            // Propagate through block's instructions.
            let range: *mut vector<Instruction, allocator<Instruction>> = Block::instructions_mut(block);
            for instruction in rt::each(
                vector::<Instruction, allocator<Instruction>>::begin_mut(range).__i,
                vector::<Instruction, allocator<Instruction>>::end_mut(range).__i,
            ) {
                rt::ok!(Instruction::recompute_definition_locations(
                    instruction,
                    &raw mut definitions,
                    &raw mut worklist
                ));
            }
        }
        let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks(&raw const (*this).cfg);
        for block in rt::values(
            vector::<*mut Block, allocator<*mut Block>>::begin(range).__i,
            vector::<*mut Block, allocator<*mut Block>>::end(range).__i,
        ) {}
    }
}
