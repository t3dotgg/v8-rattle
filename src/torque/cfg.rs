// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cfg.cc, src/torque/cfg.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::list::ListBlock;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalDefinitionLocation, OptionalMoveBaseTypePtrVector, OptionalTypePtrStack, eq_x, optional,
    optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::utility::{swap_ref, swap_ref_2};
use crate::lib::vector::{
    VectorBlockPtrAllocator_2, VectorElementOfImplCorpusTypeAllocator, VectorInstruction, VectorTypePtrAllocator,
};
use crate::src::torque::copies::lib::algorithm::remove_if;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, DefinitionLocation, DeleteRangeInstruction,
    GotoInstruction, Instruction, InstructionBaseVtable, PeekInstruction, PokeInstruction, PrintErrorInstruction,
};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{Type, TypeVtable, lower_type, print_type};
use crate::src::torque::utils::{BottomOffset, Stack, StackRange, Worklist, print_comma_separated_list_type, report_error};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub cfg: *mut ControlFlowGraph,
    pub instructions: VectorInstruction,
    pub input_types: OptionalTypePtrStack,
    pub input_definitions: OptionalDefinitionLocation,
    pub id: usize,
    pub is_deferred: bool,
}

impl Block {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalDefinitionLocation::destroy(&raw mut (*this).input_definitions);
        OptionalTypePtrStack::destroy(&raw mut (*this).input_types);
        VectorInstruction::destroy_8(&raw mut (*this).instructions);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Block::destroy(this) }
}

impl Block {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cfg: *mut ControlFlowGraph,
        id: usize,
        input_types: *mut OptionalTypePtrStack,
        is_deferred: bool,
    ) {
        (*this).cfg = cfg;
        (*this).instructions = VectorInstruction::new();

        OptionalTypePtrStack::construct_move_optional_move_3(&raw mut (*this).input_types, input_types);

        (*this).input_definitions = OptionalDefinitionLocation::new();
        (*this).id = id;
        (*this).is_deferred = is_deferred;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, instruction: *mut Instruction) {
        VectorInstruction::push_back_move_instruction(&raw mut (*this).instructions, instruction);
    }

    #[inline]
    pub unsafe fn has_input_types(this: *const Self) -> bool {
        !eq_x::<OptionalTypePtrStack>(&raw const (*this).input_types, NULLOPT)
    }

    #[inline]
    pub unsafe fn input_types(this: *const Self) -> *const Stack<*const Type> {
        OptionalTypePtrStack::deref(&raw const (*this).input_types)
    }

    #[inline]
    pub unsafe fn retype(this: *mut Self) {
        rt::local!(current_stack, Stack<*const Type>);
        Stack::<*const Type>::construct_copy(current_stack, Self::input_types(this));
        let _current_stack = rt::guard(current_stack);
        let range: *mut VectorInstruction = Self::instructions(this);
        for instruction in rt::each(VectorInstruction::begin(range).__i, VectorInstruction::end(range).__i) {
            rt::ok!(Instruction::type_instruction(instruction, current_stack, (*this).cfg));
        }
    }

    #[inline]
    pub unsafe fn instructions(this: *mut Self) -> *mut VectorInstruction { &raw mut (*this).instructions }

    #[inline]
    pub unsafe fn instructions_const(this: *const Self) -> *const VectorInstruction { &raw const (*this).instructions }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool {
        !VectorInstruction::empty(&raw const (*this).instructions) && {
            let object = Instruction::arrow(VectorInstruction::back_const(&raw const (*this).instructions));
            rt::ok!(((**(object as *const *const InstructionBaseVtable)).is_block_terminator)(object))
        }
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
        if !OptionalDefinitionLocation::to_bool(&raw const (*this).input_definitions) {
            OptionalDefinitionLocation::assign_v_3::<*const Stack<DefinitionLocation>>(
                &raw mut (*this).input_definitions,
                input_definitions,
            );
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
                    OptionalDefinitionLocation::arrow_mut_2(&raw mut (*this).input_definitions),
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
                    OptionalDefinitionLocation::arrow_mut_2(&raw mut (*this).input_definitions),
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
        !eq_x::<OptionalDefinitionLocation>(&raw const (*this).input_definitions, NULLOPT)
    }

    #[inline]
    pub unsafe fn input_definitions(this: *const Self) -> *const Stack<DefinitionLocation> {
        OptionalDefinitionLocation::deref(&raw const (*this).input_definitions)
    }

    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool { !Self::has_input_definitions(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowGraph {
    pub blocks: ListBlock,
    pub start: *mut Block,
    pub placed_blocks: VectorBlockPtrAllocator_2,
    pub end: optional<*mut Block>,
    pub return_type: optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>,
    pub next_block_id: usize,
}

impl ControlFlowGraph {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ListBlock::construct_move(&raw mut (*this).blocks, &raw mut (*p1).blocks);
        (*this).start = (*p1).start;
        (*this).placed_blocks = VectorBlockPtrAllocator_2::new_move(&raw mut (*p1).placed_blocks);
        (*this).end = (*p1).end;
        optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::construct_move_optional_move_3(
            &raw mut (*this).return_type,
            &raw mut (*p1).return_type,
        );
        (*this).next_block_id = (*p1).next_block_id;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ListBlock::assign_move(&raw mut (*this).blocks, &raw mut (*p1).blocks);
        (*this).start = (*p1).start;
        VectorBlockPtrAllocator_2::assign_move_vector_move(
            &raw mut (*this).placed_blocks,
            &raw mut (*p1).placed_blocks,
        );
        (*this).end = (*p1).end;
        optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::assign_move_type(
            &raw mut (*this).return_type,
            &raw mut (*p1).return_type,
        );
        (*this).next_block_id = (*p1).next_block_id;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::destroy_7(&raw mut (*this).return_type);
        VectorBlockPtrAllocator_2::destroy_3(&raw mut (*this).placed_blocks);
        ListBlock::destroy_block(&raw mut (*this).blocks);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, input_types: *mut Stack<*const Type>) {
        ListBlock::construct(&raw mut (*this).blocks);

        (*this).placed_blocks = VectorBlockPtrAllocator_2::new();

        (*this).end = optional::<*mut Block>::new_4();
        (*this).return_type = optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::new();

        (*this).next_block_id = 0;
        (*this).start = Self::new_block(this, &mut rt::scoped(OptionalTypePtrStack::from_v(input_types)).0, false);
        Self::place_block(this, (*this).start);
    }

    #[inline]
    pub unsafe fn new_block(
        this: *mut Self,
        input_types: *mut OptionalTypePtrStack,
        mut is_deferred: bool,
    ) -> *mut Block {
        ListBlock::emplace_back_control_flow_graph(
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
        ListBlock::back(&raw mut (*this).blocks)
    }

    #[inline]
    pub unsafe fn place_block(this: *mut Self, block: *mut Block) {
        VectorBlockPtrAllocator_2::push_back_4(&raw mut (*this).placed_blocks, block);
    }

    #[inline]
    pub unsafe fn unplace_block_if(this: *mut Self, predicate: *mut OptimizeCfgClosure) {
        let new_end: __wrap_iter<*mut *mut Block> = remove_if(
            VectorBlockPtrAllocator_2::begin(&raw mut (*this).placed_blocks),
            VectorBlockPtrAllocator_2::end(&raw mut (*this).placed_blocks),
            *predicate,
        );
        VectorBlockPtrAllocator_2::erase_wrap_iter_block(
            &raw mut (*this).placed_blocks,
            __wrap_iter::<*const *mut Block>::from_ptr(new_end),
            __wrap_iter::<*const *mut Block>::from_ptr(VectorBlockPtrAllocator_2::end(&raw mut (*this).placed_blocks)),
        );
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Block { (*this).start }

    #[inline]
    pub unsafe fn end(this: *const Self) -> optional<*mut Block> { (*this).end }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *mut Block) { (*this).end = optional::<*mut Block>::from_v_ref(end); }

    #[inline]
    pub unsafe fn set_return_type(this: *mut Self, t: *mut VectorTypePtrAllocator) {
        if !optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::to_bool(&raw const (*this).return_type)
        {
            optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::assign_v_type(
                &raw mut (*this).return_type,
                t,
            );
            return;
        }
        if !eq(
            t,
            optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::deref_mut(
                &raw mut (*this).return_type,
            ),
        ) {
            rt::local!(message, basic_stringstream);
            basic_stringstream::construct(message);
            let _message = rt::guard(message);
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"expected return type ".as_ptr(),
            );
            rt::ok!(print_comma_separated_list_type(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::deref_mut(
                    &raw mut (*this).return_type
                )
            ));
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c" instead of ".as_ptr(),
            );
            rt::ok!(print_comma_separated_list_type(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                t
            ));
            {
                rt::temp!(t_2, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t_2.p(), message);
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn blocks(this: *const Self) -> *const VectorBlockPtrAllocator_2 { &raw const (*this).placed_blocks }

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
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).current_stack = Stack::<*const Type>::new_move(&raw mut (*p1).current_stack);
        ControlFlowGraph::construct_move(&raw mut (*this).cfg, &raw mut (*p1).cfg);
        (*this).current_block = (*p1).current_block;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        Stack::<*const Type>::assign_move(&raw mut (*this).current_stack, &raw mut (*p1).current_stack);
        ControlFlowGraph::assign_move(&raw mut (*this).cfg, &raw mut (*p1).cfg);
        (*this).current_block = (*p1).current_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ControlFlowGraph::destroy(&raw mut (*this).cfg);
        Stack::<*const Type>::destroy(&raw mut (*this).current_stack);
    }
}

impl ConstructCopy<*mut CfgAssembler, 0, (), (), (), (), (), (), (), (), (), (), 0> for CfgAssembler {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CfgAssembler::construct_move(this, p1) }
}

impl AssignMove<*mut CfgAssembler, (), ()> for CfgAssembler {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { CfgAssembler::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CfgAssembler::destroy(this) }
}

impl CfgAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_types: *mut Stack<*const Type>) {
        (*this).current_stack = Stack::<*const Type>::new_move(input_types);

        {
            rt::temp!(t, Stack<*const Type>);
            ControlFlowGraph::construct(&raw mut (*this).cfg, {
                Stack::<*const Type>::construct_copy(t.p(), &raw const (*this).current_stack);
                t.live()
            });
        }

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
    pub unsafe fn new_block(this: *mut Self, input_types: *mut OptionalTypePtrStack, is_deferred: bool) -> *mut Block {
        rt::temp!(t, OptionalTypePtrStack);
        ControlFlowGraph::new_block(
            &raw mut (*this).cfg,
            {
                OptionalTypePtrStack::construct_move_optional_move_3(t.p(), input_types);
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
        swap_ref::<*mut Block>(&raw mut (*this).saved_block, &raw mut (*assembler).current_block);
        swap_ref_2::<Stack<*const Type>, false, (), (), ()>(
            &raw mut (*this).saved_stack,
            &raw mut (*assembler).current_stack,
        );
        ControlFlowGraph::place_block(&raw mut (*assembler).cfg, block);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        swap_ref::<*mut Block>(&raw mut (*this).saved_block, &raw mut (*(*this).assembler).current_block);
        swap_ref_2::<Stack<*const Type>, false, (), (), ()>(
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
        if !OptionalTypePtrStack::to_bool(&raw const (*this).input_types) {
            OptionalTypePtrStack::assign_v_3::<*const Stack<*const Type>>(&raw mut (*this).input_types, input_types);
            return;
        } else if Stack::<*const Type>::eq(OptionalTypePtrStack::deref_mut(&raw mut (*this).input_types), input_types) {
            return;
        }
        rt::scoped!(Stack<*const Type>, merged_types = Stack::<*const Type>::new());
        let mut widened = false;
        let mut c2_iterator: *const *const Type = Stack::<*const Type>::begin_const(input_types);
        let range: *mut Stack<*const Type> = OptionalTypePtrStack::deref_mut(&raw mut (*this).input_types);
        for c1 in rt::values(Stack::<*const Type>::begin(range), Stack::<*const Type>::end(range)) {
            let merged_type: *const Type = rt::ok!(TypeOracle::get_union_type_type(c1, *c2_iterator));
            c2_iterator = c2_iterator.add(1);
            if !((**(merged_type as *const *const TypeVtable)).is_subtype_of)(merged_type, c1) {
                widened = true;
            }
            Stack::<*const Type>::push(&raw mut merged_types, merged_type);
        }
        if Stack::<*const Type>::size(&raw const merged_types)
            == Stack::<*const Type>::size(OptionalTypePtrStack::arrow_mut_2(&raw mut (*this).input_types))
        {
            if widened {
                OptionalTypePtrStack::assign_v_ref(&raw mut (*this).input_types, &raw mut merged_types);
                rt::ok!(Self::retype(this));
            }
            return;
        }
        rt::local!(error, basic_stringstream);
        basic_stringstream::construct(error);
        let _error = rt::guard(error);
        print_str(
            (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"incompatible types at branch:\n".as_ptr(),
        );
        let mut i = Stack::<*const Type>::size(OptionalTypePtrStack::arrow_mut_2(&raw mut (*this).input_types))
            .max(Stack::<*const Type>::size(input_types))
            .wrapping_sub(1) as isize;
        while i >= 0 {
            let mut left: optional<*const Type> = optional::<*const Type>::new_3();
            let mut right: optional<*const Type> = optional::<*const Type>::new_3();
            if (i as usize) < Stack::<*const Type>::size(input_types) {
                left = optional::<*const Type>::from_v_2(*Stack::<*const Type>::peek(
                    input_types,
                    BottomOffset { offset: i as usize },
                ));
            }
            if (i as usize)
                < Stack::<*const Type>::size(OptionalTypePtrStack::arrow_mut_2(&raw mut (*this).input_types))
            {
                right = optional::<*const Type>::from_v_2(*Stack::<*const Type>::peek(
                    OptionalTypePtrStack::arrow_mut_2(&raw mut (*this).input_types),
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
                        (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        *optional::<*const Type>::deref_mut(&raw mut left)
                    )),
                    c"\n".as_ptr(),
                );
            } else {
                if left.to_bool() {
                    rt::ok!(print_type(
                        (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        *optional::<*const Type>::deref_mut(&raw mut left)
                    ));
                } else {
                    print_str(
                        (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                print_str(
                    (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"   =>   ".as_ptr(),
                );
                if right.to_bool() {
                    rt::ok!(print_type(
                        (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        *optional::<*const Type>::deref_mut(&raw mut right)
                    ));
                } else {
                    print_str(
                        (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                print_str(
                    (error as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n".as_ptr(),
                );
            }
            i -= 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            {
                report_error::<*mut basic_string<i8>, basic_string<i8>>({
                    basic_stringstream::str(t.p(), error);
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
        rt::scoped!(VectorTypePtrAllocator, lowered_types = VectorTypePtrAllocator::new());
        if type_.to_bool() {
            {
                rt::temp!(t, VectorTypePtrAllocator);
                VectorTypePtrAllocator::assign_move_vector_move(&raw mut lowered_types, {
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
                            optional::<*const Type>::from_v_ref(*VectorTypePtrAllocator::index(
                                &raw mut lowered_types,
                                i,
                            ))
                        } else {
                            optional::<*const Type>::new_3()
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
        rt::scoped!(VectorTypePtrAllocator, lowered_types = VectorTypePtrAllocator::new());
        if type_.to_bool() {
            {
                rt::temp!(t, VectorTypePtrAllocator);
                VectorTypePtrAllocator::assign_move_vector_move(&raw mut lowered_types, {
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
                            optional::<*const Type>::from_v_ref(*VectorTypePtrAllocator::index(
                                &raw mut lowered_types,
                                i as usize,
                            ))
                        } else {
                            optional::<*const Type>::new_3()
                        }
                    ))
                    .0
                ))
                .0
            ));
            i -= 1;
        }
    }

    pub unsafe fn print(this: *mut Self, s: *mut basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, PrintErrorInstruction);
            rt::temp!(t_3, Instruction);
            Self::emit(this, {
                *t_3.p() = Instruction::new_2::<PrintErrorInstruction>({
                    PrintErrorInstruction::construct(t_2.p(), {
                        <basic_string<i8>>::construct_move(t.p(), s);
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn assertion_failure(this: *mut Self, message: *mut basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::emit(this, {
                *t_3.p() = Instruction::new_2::<AbortInstruction>({
                    AbortInstruction::construct(t_2.p(), AbortInstructionKind::AssertionFailure, {
                        <basic_string<i8>>::construct_move(t.p(), message);
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn unreachable(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::emit(this, {
                *t_3.p() = Instruction::new_2::<AbortInstruction>({
                    AbortInstruction::construct(t_2.p(), AbortInstructionKind::Unreachable, {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn debug_break(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::emit(this, {
                *t_3.p() = Instruction::new_2::<AbortInstruction>({
                    AbortInstruction::construct(t_2.p(), AbortInstructionKind::DebugBreak, {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            });
        }
    }
}

pub unsafe fn count_block_predecessors(ret: *mut VectorElementOfImplCorpusTypeAllocator, cfg: *const ControlFlowGraph) {
    VectorElementOfImplCorpusTypeAllocator::construct_with_x_usize(ret, ControlFlowGraph::number_of_block_ids(cfg), &0);
    let _count = rt::guard(ret);
    *VectorElementOfImplCorpusTypeAllocator::index(ret, Block::id(ControlFlowGraph::start(cfg))) = 1;
    let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks(cfg);
    let mut begin: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::begin_const(range);
    let end: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::end_const(range);
    while !eq_wrap_iter_wrap_iter::<*mut Block>(begin, end) {
        {
            let block = *begin.deref() as *const Block;
            rt::scoped!(VectorBlockPtrAllocator_2, successors = VectorBlockPtrAllocator_2::new());
            let range_2: *const VectorInstruction = Block::instructions_const(block);
            for instruction in
                rt::each(VectorInstruction::begin_const(range_2).__i, VectorInstruction::end_const(range_2).__i)
            {
                let object = Instruction::arrow(instruction);
                ((**(object as *const *const InstructionBaseVtable)).append_successor_blocks)(
                    object,
                    &raw mut successors,
                );
            }
            for successor in rt::values(
                VectorBlockPtrAllocator_2::begin(&raw mut successors).__i,
                VectorBlockPtrAllocator_2::end(&raw mut successors).__i,
            ) {
                let p = VectorElementOfImplCorpusTypeAllocator::index(ret, Block::id(successor));
                *p = (*p).wrapping_add(1);
            }
        }
        __wrap_iter::<*const *mut Block>::inc(&raw mut begin);
    }
    core::mem::forget(_count);
}

impl CfgAssembler {
    pub unsafe fn optimize_cfg(this: *mut Self) {
        rt::local!(predecessor_count, VectorElementOfImplCorpusTypeAllocator);
        count_block_predecessors(predecessor_count, &raw const (*this).cfg);
        let _predecessor_count = rt::guard(predecessor_count);
        let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks(&raw const (*this).cfg);
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(range).__i,
            VectorBlockPtrAllocator_2::end_const(range).__i,
        ) {
            if ControlFlowGraph::end(&raw const (*this).cfg).to_bool()
                && *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end(&raw const (*this).cfg)) == block
            {
                continue;
            }
            if *VectorElementOfImplCorpusTypeAllocator::index(predecessor_count, Block::id(block)) == 0 {
                continue;
            }
            while !VectorInstruction::empty(Block::instructions(block)) {
                let instruction = VectorInstruction::back(Block::instructions(block)) as *const Instruction;
                if !Instruction::is(instruction) {
                    break;
                }
                let destination = (*Instruction::cast::<GotoInstruction>(instruction)).destination;
                if destination == block {
                    break;
                }
                if ControlFlowGraph::end(&raw const (*this).cfg).to_bool()
                    && *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end(&raw const (*this).cfg))
                        == destination
                {
                    break;
                }
                if *VectorElementOfImplCorpusTypeAllocator::index(predecessor_count, Block::id(destination)) != 1 {
                    break;
                }
                VectorInstruction::pop_back_2(Block::instructions(block));
                VectorInstruction::insert_with_last_instruction(
                    Block::instructions(block),
                    __wrap_iter::<*const Instruction>::from_ptr(VectorInstruction::end(Block::instructions(block))),
                    VectorInstruction::begin(Block::instructions(destination)),
                    VectorInstruction::end(Block::instructions(destination)),
                );
                let p = VectorElementOfImplCorpusTypeAllocator::index(predecessor_count, Block::id(destination));
                *p = (*p).wrapping_sub(1);
            }
        }
        ControlFlowGraph::unplace_block_if(&raw mut (*this).cfg, &mut OptimizeCfgClosure { predecessor_count });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeCfgClosure {
    pub predecessor_count: *mut VectorElementOfImplCorpusTypeAllocator,
}

impl OptimizeCfgClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, b: *mut Block) -> bool {
        *VectorElementOfImplCorpusTypeAllocator::index((*this).predecessor_count, Block::id(b)) == 0
    }
}

impl Call<*mut Block, bool, 0, (), 0> for OptimizeCfgClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, b: *mut Block) -> bool { OptimizeCfgClosure::call(this, b) }
}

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
            rt::local!(definitions, Stack<DefinitionLocation>);
            Stack::<DefinitionLocation>::construct_copy(definitions, Block::input_definitions(block));
            let _definitions = rt::guard(definitions);
            // Propagate through block's instructions.
            let range: *mut VectorInstruction = Block::instructions(block);
            for instruction in rt::each(VectorInstruction::begin(range).__i, VectorInstruction::end(range).__i) {
                rt::ok!(Instruction::recompute_definition_locations(instruction, definitions, &raw mut worklist));
            }
        }
        let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks(&raw const (*this).cfg);
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(range).__i,
            VectorBlockPtrAllocator_2::end_const(range).__i,
        ) {}
    }
}
