// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cfg.cc, src/torque/cfg.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__algorithm::remove_if::remove_if___wrap_iter_Block_ptr_ptr_Lambda;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Block_ptr_ptr, __wrap_iter_const_Instruction_ptr, op_eq___wrap_iter_const_Block_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__optional::comparison::{op_eq_Stack_DefinitionLocation, op_eq_Stack_const_Type_ptr};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_Stack_DefinitionLocation, optional_Stack_const_Type_ptr, optional_const_Type_ptr,
    optional_vector_const_Type_ptr,
};
use crate::src::torque::copies::lib::__utility::swap::{swap_Block_ptr, swap_Stack_const_Type_ptr};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{vector_Block_ptr, vector_Instruction, vector_const_Type_ptr};
use crate::src::torque::copies::lib::list::list_Block;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, DefinitionLocation, DeleteRangeInstruction, GotoInstruction, Instruction,
    InstructionBase_vtable, PeekInstruction, PokeInstruction, PrintErrorInstruction, abort_instruction_kind,
};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{LowerType, Type_vtable, op_shl};
use crate::src::torque::utils::{
    BottomOffset, PrintCommaSeparatedList_vector_const_Type_ptr, ReportError_string, StackRange,
    Stack_DefinitionLocation, Stack_const_Type_ptr, Worklist_Block_ptr,
};

impl Block {
    pub unsafe fn SetInputTypes(this: *mut Self, input_types: *const Stack_const_Type_ptr) {
        if !optional_Stack_const_Type_ptr::to_bool(&raw const (*this).input_types_) {
            optional_Stack_const_Type_ptr::__Cr_op_assign_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_444_83da0(
                &raw mut (*this).input_types_,
                input_types,
            );
            return;
        } else if Stack_const_Type_ptr::op_eq(
            optional_Stack_const_Type_ptr::op_deref(&raw mut (*this).input_types_),
            input_types,
        ) {
            return;
        }
        let mut merged_types = Stack_const_Type_ptr::new();
        let _merged_types = rt::guard(&raw mut merged_types);
        let mut widened: bool = false;
        let mut c2_iterator = Stack_const_Type_ptr::begin_const(input_types);
        let range_1: *mut Stack_const_Type_ptr = optional_Stack_const_Type_ptr::op_deref(&raw mut (*this).input_types_);
        for c1 in rt::values(Stack_const_Type_ptr::begin(range_1), Stack_const_Type_ptr::end(range_1)) {
            let merged_type = rt::ok!(TypeOracle::GetUnionType_Type_ptr(c1, *c2_iterator));
            c2_iterator = c2_iterator.add(1);
            if !((**(merged_type as *const *const Type_vtable)).IsSubtypeOf)(merged_type, c1) {
                widened = true;
            }
            Stack_const_Type_ptr::Push(&raw mut merged_types, merged_type);
        }
        if Stack_const_Type_ptr::Size(&raw const merged_types)
            == Stack_const_Type_ptr::Size(optional_Stack_const_Type_ptr::op_arrow(&raw mut (*this).input_types_))
        {
            if widened {
                optional_Stack_const_Type_ptr::__Cr_op_assign_Stack_const_Type_ptr_ref_0_Stack_const_Type_ptr_ref_444_a2bce(&raw mut (*this).input_types_, &raw mut merged_types);
                rt::ok!(Self::Retype(this));
            }
            return;
        }
        rt::large!(error, stringstream);
        stringstream::ctor(error);
        let _error = rt::guard(error);
        op_shl_char_traits_i8_i8_ptr(
            (error as *mut u8).add(16) as *mut ostream,
            c"incompatible types at branch:\n".as_ptr(),
        );
        let mut i = Stack_const_Type_ptr::Size(optional_Stack_const_Type_ptr::op_arrow(&raw mut (*this).input_types_))
            .max(Stack_const_Type_ptr::Size(input_types))
            .wrapping_sub(1) as isize;
        while i >= 0 {
            let mut left = optional_const_Type_ptr::new();
            let mut right = optional_const_Type_ptr::new();
            if (i as usize) < Stack_const_Type_ptr::Size(input_types) {
                left = optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(
                    *Stack_const_Type_ptr::Peek(input_types, BottomOffset { offset: i as usize }),
                );
            }
            if (i as usize)
                < Stack_const_Type_ptr::Size(optional_Stack_const_Type_ptr::op_arrow(&raw mut (*this).input_types_))
            {
                right = optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(
                    *Stack_const_Type_ptr::Peek(
                        optional_Stack_const_Type_ptr::op_arrow(&raw mut (*this).input_types_),
                        BottomOffset { offset: i as usize },
                    ),
                );
            }
            if left.to_bool()
                && right.to_bool()
                && *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut left)
                    == *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut right)
            {
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl(
                        (error as *mut u8).add(16) as *mut ostream,
                        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut left)
                    )),
                    c"\n".as_ptr(),
                );
            } else {
                if left.to_bool() {
                    rt::ok!(op_shl(
                        (error as *mut u8).add(16) as *mut ostream,
                        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut left)
                    ));
                } else {
                    op_shl_char_traits_i8_i8_ptr((error as *mut u8).add(16) as *mut ostream, c"/*missing*/".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr((error as *mut u8).add(16) as *mut ostream, c"   =>   ".as_ptr());
                if right.to_bool() {
                    rt::ok!(op_shl(
                        (error as *mut u8).add(16) as *mut ostream,
                        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut right)
                    ));
                } else {
                    op_shl_char_traits_i8_i8_ptr((error as *mut u8).add(16) as *mut ostream, c"/*missing*/".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr((error as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
            }
            i = i.wrapping_sub(1);
        }
        {
            rt::temp!(t_1, string);
            {
                ReportError_string({
                    stringstream::str__const(t_1.p(), error);
                    t_1.live()
                });
                return rt::nothing();
            }
        }
    }
}

impl CfgAssembler {
    pub unsafe fn Bind(this: *mut Self, block: *mut Block) {
        (*this).current_block_ = block;
        Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_7d576(
            &raw mut (*this).current_stack_,
            Block::InputTypes(block),
        );
        ControlFlowGraph::PlaceBlock(&raw mut (*this).cfg_, block);
    }

    pub unsafe fn Goto(this: *mut Self, block: *mut Block) {
        if Block::HasInputTypes(block) {
            rt::ok!(Self::DropTo(this, Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))));
        }
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_GotoInstruction(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
    }

    pub unsafe fn Goto_usize(this: *mut Self, block: *mut Block, preserved_slots: usize) -> StackRange {
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_DeleteRangeInstruction(
                &mut rt::scoped(DeleteRangeInstruction::new(StackRange::new(
                    Stack_const_Type_ptr::AboveTop(Block::InputTypes(block)).op_sub(preserved_slots),
                    Stack_const_Type_ptr::AboveTop(Self::CurrentStack(this)).op_sub(preserved_slots)
                )))
                .0
            ))
            .0
        ));
        let preserved_slot_range = Self::TopRange(this, preserved_slots);
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_GotoInstruction(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
        preserved_slot_range
    }

    pub unsafe fn Branch(this: *mut Self, if_true: *mut Block, if_false: *mut Block) {
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_BranchInstruction(
                &mut rt::scoped(BranchInstruction::new_Block_ptr(if_true, if_false)).0
            ))
            .0
        ));
    }

    // Delete the specified range of slots, moving upper slots to fill the gap.
    pub unsafe fn DeleteRange(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_DeleteRangeInstruction(
                &mut rt::scoped(DeleteRangeInstruction::new(range)).0
            ))
            .0
        ));
    }

    pub unsafe fn DropTo(this: *mut Self, new_level: BottomOffset) {
        rt::ok!(Self::DeleteRange(
            this,
            StackRange::new(new_level, Stack_const_Type_ptr::AboveTop(Self::CurrentStack(this)))
        ));
    }

    pub unsafe fn Peek(this: *mut Self, range: StackRange, mut type_: optional_const_Type_ptr) -> StackRange {
        let mut lowered_types = vector_const_Type_ptr::new();
        let _lowered_types = rt::guard(&raw mut lowered_types);
        if type_.to_bool() {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_72ad9(&raw mut lowered_types, {
                    rt::ok!(LowerType(t_1.p(), *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_)));
                    t_1.live()
                })
            };
        }
        for i in 0..range.Size() {
            rt::ok!(Self::Emit(
                this,
                &mut rt::scoped(Instruction::new_PeekInstruction(
                    &mut rt::scoped(PeekInstruction::new_BottomOffset(
                        range.begin().op_add(i),
                        if type_.to_bool() {
                            optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(
                                *vector_const_Type_ptr::op_index(&raw mut lowered_types, i),
                            )
                        } else {
                            optional_const_Type_ptr::new()
                        }
                    ))
                    .0
                ))
                .0
            ));
        }
        Self::TopRange(this, range.Size())
    }

    pub unsafe fn Poke(
        this: *mut Self,
        destination: StackRange,
        origin: StackRange,
        mut type_: optional_const_Type_ptr,
    ) {
        let mut lowered_types = vector_const_Type_ptr::new();
        let _lowered_types = rt::guard(&raw mut lowered_types);
        if type_.to_bool() {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_72ad9(&raw mut lowered_types, {
                    rt::ok!(LowerType(t_1.p(), *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_)));
                    t_1.live()
                })
            };
        }
        let mut i = origin.Size().wrapping_sub(1) as isize;
        while i >= 0 {
            rt::ok!(Self::Emit(
                this,
                &mut rt::scoped(Instruction::new_PokeInstruction(
                    &mut rt::scoped(PokeInstruction::new_BottomOffset(
                        destination.begin().op_add(i as usize),
                        if type_.to_bool() {
                            optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(
                                *vector_const_Type_ptr::op_index(&raw mut lowered_types, i as usize),
                            )
                        } else {
                            optional_const_Type_ptr::new()
                        }
                    ))
                    .0
                ))
                .0
            ));
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn Print(this: *mut Self, s: *mut string) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, PrintErrorInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_PrintErrorInstruction({
                    PrintErrorInstruction::ctor(t_1.p(), {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), s);
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn AssertionFailure(this: *mut Self, message: *mut string) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kAssertionFailure, {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), message);
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn Unreachable(this: *mut Self) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kUnreachable, {
                        string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn DebugBreak(this: *mut Self) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kDebugBreak, {
                        string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }
}

pub unsafe fn CountBlockPredecessors(ret: *mut vector_usize, cfg: *const ControlFlowGraph) {
    vector_usize::__Cr_ctor_usize_usize_ref_7ee43(ret, ControlFlowGraph::NumberOfBlockIds(cfg), &0);
    let _count = rt::guard(ret);
    *vector_usize::__Cr_op_index_usize_e30b7(ret, Block::id(ControlFlowGraph::start(cfg))) = 1;
    let range_1: *const vector_Block_ptr = ControlFlowGraph::blocks(cfg);
    let mut begin_1 = vector_Block_ptr::begin_const(range_1);
    let end_1 = vector_Block_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Block_ptr_ptr_ref(begin_1, end_1) {
        {
            let block = *begin_1.op_deref() as *const Block;
            let mut successors = vector_Block_ptr::new();
            let _successors = rt::guard(&raw mut successors);
            let range_2: *const vector_Instruction = Block::instructions_const(block);
            for instruction in
                rt::each(vector_Instruction::begin_const(range_2).__i_, vector_Instruction::end_const(range_2).__i_)
            {
                let this_1 = Instruction::op_arrow(instruction);
                ((**(this_1 as *const *const InstructionBase_vtable)).AppendSuccessorBlocks)(
                    this_1,
                    &raw mut successors,
                );
            }
            for successor in rt::values(
                vector_Block_ptr::begin(&raw mut successors).__i_,
                vector_Block_ptr::end(&raw mut successors).__i_,
            ) {
                let p_2 = vector_usize::__Cr_op_index_usize_e30b7(ret, Block::id(successor));
                *p_2 = (*p_2).wrapping_add(1);
            }
        }
        __wrap_iter_const_Block_ptr_ptr::op_inc(&raw mut begin_1);
    }
    _count.forget();
}

impl CfgAssembler {
    pub unsafe fn OptimizeCfg(this: *mut Self) {
        let mut predecessor_count = rt::room!(vector_usize);
        CountBlockPredecessors(&raw mut predecessor_count, &raw const (*this).cfg_);
        let _predecessor_count = rt::guard(&raw mut predecessor_count);
        let range_1: *const vector_Block_ptr = ControlFlowGraph::blocks(&raw const (*this).cfg_);
        for block in rt::values(vector_Block_ptr::begin_const(range_1).__i_, vector_Block_ptr::end_const(range_1).__i_)
        {
            if ControlFlowGraph::end(&raw const (*this).cfg_).to_bool()
                && *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end(&raw const (*this).cfg_))
                    == block
            {
                continue;
            }
            if *vector_usize::__Cr_op_index_usize_e30b7(&raw mut predecessor_count, Block::id(block)) == 0 {
                continue;
            }
            while !vector_Instruction::empty(Block::instructions(block)) {
                let instruction: *const Instruction = vector_Instruction::back(Block::instructions(block));
                if !Instruction::Is_GotoInstruction(instruction) {
                    break;
                }
                let destination = (*Instruction::Cast_GotoInstruction(instruction)).destination;
                if destination == block {
                    break;
                }
                if ControlFlowGraph::end(&raw const (*this).cfg_).to_bool()
                    && *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end(&raw const (*this).cfg_))
                        == destination
                {
                    break;
                }
                if *vector_usize::__Cr_op_index_usize_e30b7(&raw mut predecessor_count, Block::id(destination)) != 1 {
                    break;
                }
                vector_Instruction::pop_back(Block::instructions(block));
                vector_Instruction::insert___wrap_iter_Instruction_ptr_0(
                    Block::instructions(block),
                    __wrap_iter_const_Instruction_ptr::new_Instruction_ptr_0(vector_Instruction::end(
                        Block::instructions(block),
                    )),
                    vector_Instruction::begin(Block::instructions(destination)),
                    vector_Instruction::end(Block::instructions(destination)),
                );
                let p_1 = vector_usize::__Cr_op_index_usize_e30b7(&raw mut predecessor_count, Block::id(destination));
                *p_1 = (*p_1).wrapping_sub(1);
            }
        }
        ControlFlowGraph::UnplaceBlockIf_Lambda(
            &raw mut (*this).cfg_,
            &mut CfgAssembler_OptimizeCfg_Lambda { predecessor_count: &raw mut predecessor_count },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler_OptimizeCfg_Lambda {
    pub predecessor_count: *mut vector_usize,
}

impl CfgAssembler_OptimizeCfg_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, b: *mut Block) -> bool {
        *vector_usize::__Cr_op_index_usize_e30b7((*this).predecessor_count, Block::id(b)) == 0
    }
}

impl CfgAssembler {
    pub unsafe fn ComputeInputDefinitions(this: *mut Self) {
        let mut worklist = Worklist_Block_ptr::new();
        let _worklist = rt::guard(&raw mut worklist);
        // Setup start block.
        let mut parameter_defs = Stack_DefinitionLocation::new();
        let _parameter_defs = rt::guard(&raw mut parameter_defs);
        let mut i: usize = 0;
        while i < ControlFlowGraph::ParameterCount(&raw const (*this).cfg_) {
            Stack_DefinitionLocation::Push(&raw mut parameter_defs, DefinitionLocation::Parameter(i));
            i = i.wrapping_add(1);
        }
        Block::MergeInputDefinitions(
            ControlFlowGraph::start(&raw const (*this).cfg_),
            &raw const parameter_defs,
            &raw mut worklist,
        );
        // Run fixpoint algorithm.
        while !Worklist_Block_ptr::IsEmpty(&raw const worklist) {
            let block = Worklist_Block_ptr::Dequeue(&raw mut worklist);
            let mut definitions = rt::room!(Stack_DefinitionLocation);
            Stack_DefinitionLocation::ctor(&raw mut definitions, Block::InputDefinitions(block));
            let _definitions = rt::guard(&raw mut definitions);
            // Propagate through block's instructions.
            let range_1: *mut vector_Instruction = Block::instructions(block);
            for instruction in rt::each(vector_Instruction::begin(range_1).__i_, vector_Instruction::end(range_1).__i_)
            {
                rt::ok!(Instruction::RecomputeDefinitionLocations(
                    instruction,
                    &raw mut definitions,
                    &raw mut worklist
                ));
            }
        }
        let range_2: *const vector_Block_ptr = ControlFlowGraph::blocks(&raw const (*this).cfg_);
        for block in rt::values(vector_Block_ptr::begin_const(range_2).__i_, vector_Block_ptr::end_const(range_2).__i_)
        {
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub cfg_: *mut ControlFlowGraph,
    pub instructions_: vector_Instruction,
    pub input_types_: optional_Stack_const_Type_ptr,
    pub input_definitions_: optional_Stack_DefinitionLocation,
    pub id_: usize,
    pub is_deferred_: bool,
}

impl Block {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_Stack_DefinitionLocation::dtor(&raw mut (*this).input_definitions_);
        optional_Stack_const_Type_ptr::dtor(&raw mut (*this).input_types_);
        vector_Instruction::dtor(&raw mut (*this).instructions_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        cfg: *mut ControlFlowGraph,
        id: usize,
        input_types: *mut optional_Stack_const_Type_ptr,
        is_deferred: bool,
    ) {
        (*this).cfg_ = cfg;
        (*this).instructions_ = vector_Instruction::new();
        optional_Stack_const_Type_ptr::ctor(&raw mut (*this).input_types_, input_types);
        (*this).input_definitions_ = optional_Stack_DefinitionLocation::new();
        (*this).id_ = id;
        (*this).is_deferred_ = is_deferred;
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, instruction: *mut Instruction) {
        vector_Instruction::push_back(&raw mut (*this).instructions_, instruction);
    }

    #[inline]
    pub unsafe fn HasInputTypes(this: *const Self) -> bool {
        !op_eq_Stack_const_Type_ptr(&raw const (*this).input_types_, nullopt)
    }

    #[inline]
    pub unsafe fn InputTypes(this: *const Self) -> *const Stack_const_Type_ptr {
        optional_Stack_const_Type_ptr::op_deref_const(&raw const (*this).input_types_)
    }

    #[inline]
    pub unsafe fn Retype(this: *mut Self) {
        let mut current_stack = rt::room!(Stack_const_Type_ptr);
        Stack_const_Type_ptr::ctor(&raw mut current_stack, Self::InputTypes(this));
        let _current_stack = rt::guard(&raw mut current_stack);
        let range_1: *mut vector_Instruction = Self::instructions(this);
        for instruction in rt::each(vector_Instruction::begin(range_1).__i_, vector_Instruction::end(range_1).__i_) {
            rt::ok!(Instruction::TypeInstruction(instruction, &raw mut current_stack, (*this).cfg_));
        }
    }

    #[inline]
    pub unsafe fn instructions(this: *mut Self) -> *mut vector_Instruction { &raw mut (*this).instructions_ }

    #[inline]
    pub unsafe fn instructions_const(this: *const Self) -> *const vector_Instruction {
        &raw const (*this).instructions_
    }

    #[inline]
    pub unsafe fn IsComplete(this: *const Self) -> bool {
        !vector_Instruction::empty(&raw const (*this).instructions_) && {
            let this_1 = Instruction::op_arrow(vector_Instruction::back_const(&raw const (*this).instructions_));
            rt::ok!(((**(this_1 as *const *const InstructionBase_vtable)).IsBlockTerminator)(this_1))
        }
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id_ }

    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).is_deferred_ }

    #[inline]
    pub unsafe fn MergeInputDefinitions(
        this: *mut Self,
        input_definitions: *const Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        if !optional_Stack_DefinitionLocation::to_bool(&raw const (*this).input_definitions_) {
            optional_Stack_DefinitionLocation::op_assign_Stack_DefinitionLocation_ref_0(
                &raw mut (*this).input_definitions_,
                input_definitions,
            );
            if !worklist.is_null() {
                Worklist_Block_ptr::Enqueue(worklist, this);
            }
            return;
        }
        let mut changed: bool = false;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_DefinitionLocation::AboveTop(input_definitions)) {
            'next: {
                let current: *const DefinitionLocation = Stack_DefinitionLocation::Peek(
                    optional_Stack_DefinitionLocation::op_arrow(&raw mut (*this).input_definitions_),
                    i,
                );
                let input: *const DefinitionLocation = Stack_DefinitionLocation::Peek(input_definitions, i);
                if DefinitionLocation::op_eq(current, input) {
                    break 'next;
                }
                if DefinitionLocation::op_eq(current, &DefinitionLocation::Phi(this, i.offset)) {
                    break 'next;
                }
                Stack_DefinitionLocation::Poke(
                    optional_Stack_DefinitionLocation::op_arrow(&raw mut (*this).input_definitions_),
                    i,
                    DefinitionLocation::Phi(this, i.offset),
                );
                changed = true;
            }
            BottomOffset::op_inc(&raw mut i);
        }
        if changed && !worklist.is_null() {
            Worklist_Block_ptr::Enqueue(worklist, this);
        }
    }

    #[inline]
    pub unsafe fn HasInputDefinitions(this: *const Self) -> bool {
        !op_eq_Stack_DefinitionLocation(&raw const (*this).input_definitions_, nullopt)
    }

    #[inline]
    pub unsafe fn InputDefinitions(this: *const Self) -> *const Stack_DefinitionLocation {
        optional_Stack_DefinitionLocation::op_deref(&raw const (*this).input_definitions_)
    }

    #[inline]
    pub unsafe fn IsDead(this: *const Self) -> bool { !Self::HasInputDefinitions(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowGraph {
    pub blocks_: list_Block,
    pub start_: *mut Block,
    pub placed_blocks_: vector_Block_ptr,
    pub end_: optional_Block_ptr,
    pub return_type_: optional_vector_const_Type_ptr,
    pub next_block_id_: usize,
}

impl rt::Destroy for ControlFlowGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlFlowGraph) { ControlFlowGraph::dtor(this) }
}

impl ControlFlowGraph {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        list_Block::ctor_list_Block_ref(&raw mut (*this).blocks_, &raw mut (*p1).blocks_);
        (*this).start_ = (*p1).start_;
        (*this).placed_blocks_ = vector_Block_ptr::new_vector_Block_ptr_ref(&raw mut (*p1).placed_blocks_);
        (*this).end_ = (*p1).end_;
        optional_vector_const_Type_ptr::ctor(&raw mut (*this).return_type_, &raw mut (*p1).return_type_);
        (*this).next_block_id_ = (*p1).next_block_id_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        list_Block::op_assign(&raw mut (*this).blocks_, &raw mut (*p1).blocks_);
        (*this).start_ = (*p1).start_;
        vector_Block_ptr::__Cr_op_assign_vector_Block_ptr_ref_88643(
            &raw mut (*this).placed_blocks_,
            &raw mut (*p1).placed_blocks_,
        );
        (*this).end_ = (*p1).end_;
        optional_vector_const_Type_ptr::op_assign(&raw mut (*this).return_type_, &raw mut (*p1).return_type_);
        (*this).next_block_id_ = (*p1).next_block_id_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_vector_const_Type_ptr::dtor(&raw mut (*this).return_type_);
        vector_Block_ptr::dtor(&raw mut (*this).placed_blocks_);
        list_Block::dtor(&raw mut (*this).blocks_);
    }

    #[inline]
    pub unsafe fn ctor_Stack_const_Type_ptr(this: *mut Self, input_types: *mut Stack_const_Type_ptr) {
        list_Block::ctor(&raw mut (*this).blocks_);
        (*this).placed_blocks_ = vector_Block_ptr::new();
        (*this).end_ = optional_Block_ptr::new();
        (*this).return_type_ = optional_vector_const_Type_ptr::new();
        (*this).next_block_id_ = 0;
        (*this).start_ = Self::NewBlock(
            this,
            &mut rt::scoped(optional_Stack_const_Type_ptr::new_Stack_const_Type_ptr_0(input_types)).0,
            false,
        );
        Self::PlaceBlock(this, (*this).start_);
    }

    #[inline]
    pub unsafe fn NewBlock(
        this: *mut Self,
        input_types: *mut optional_Stack_const_Type_ptr,
        mut is_deferred: bool,
    ) -> *mut Block {
        list_Block::emplace_back_e803(
            &raw mut (*this).blocks_,
            &mut { this },
            &mut {
                let v_1 = (*this).next_block_id_;
                (*this).next_block_id_ = v_1.wrapping_add(1);
                v_1
            },
            input_types,
            &raw mut is_deferred,
        );
        list_Block::back(&raw mut (*this).blocks_)
    }

    #[inline]
    pub unsafe fn PlaceBlock(this: *mut Self, block: *mut Block) {
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(&raw mut (*this).placed_blocks_, &raw const block);
    }

    #[inline]
    pub unsafe fn UnplaceBlockIf_Lambda(this: *mut Self, predicate: *mut CfgAssembler_OptimizeCfg_Lambda) {
        let newEnd = remove_if___wrap_iter_Block_ptr_ptr_Lambda(
            vector_Block_ptr::begin(&raw mut (*this).placed_blocks_),
            vector_Block_ptr::end(&raw mut (*this).placed_blocks_),
            *predicate,
        );
        vector_Block_ptr::erase(
            &raw mut (*this).placed_blocks_,
            __wrap_iter_const_Block_ptr_ptr::new_Block_ptr_ptr_0(newEnd),
            __wrap_iter_const_Block_ptr_ptr::new_Block_ptr_ptr_0(vector_Block_ptr::end(
                &raw mut (*this).placed_blocks_,
            )),
        );
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Block { (*this).start_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> optional_Block_ptr { (*this).end_ }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *mut Block) {
        (*this).end_ = optional_Block_ptr::new_Block_ptr_ref_0(end);
    }

    #[inline]
    pub unsafe fn SetReturnType(this: *mut Self, t: *mut vector_const_Type_ptr) {
        if !optional_vector_const_Type_ptr::to_bool(&raw const (*this).return_type_) {
            optional_vector_const_Type_ptr::op_assign_vector_const_Type_ptr_ref_0(&raw mut (*this).return_type_, t);
            return;
        }
        if !op_eq_const_Type_ptr_2185(t, optional_vector_const_Type_ptr::op_deref(&raw mut (*this).return_type_)) {
            rt::large!(message, stringstream);
            stringstream::ctor(message);
            let _message = rt::guard(message);
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(16) as *mut ostream,
                c"expected return type ".as_ptr(),
            );
            rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr(
                (message as *mut u8).add(16) as *mut ostream,
                optional_vector_const_Type_ptr::op_deref(&raw mut (*this).return_type_)
            ));
            op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(16) as *mut ostream, c" instead of ".as_ptr());
            rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr((message as *mut u8).add(16) as *mut ostream, t));
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), message);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn blocks(this: *const Self) -> *const vector_Block_ptr { &raw const (*this).placed_blocks_ }

    #[inline]
    pub unsafe fn NumberOfBlockIds(this: *const Self) -> usize { (*this).next_block_id_ }

    #[inline]
    pub unsafe fn ParameterCount(this: *const Self) -> usize {
        if !(*this).start_.is_null() { Stack_const_Type_ptr::Size(Block::InputTypes((*this).start_)) } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler {
    pub current_stack_: Stack_const_Type_ptr,
    pub cfg_: ControlFlowGraph,
    pub current_block_: *mut Block,
}

impl rt::Destroy for CfgAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssembler) { CfgAssembler::dtor(this) }
}

impl CfgAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).current_stack_ = Stack_const_Type_ptr::new_Stack_const_Type_ptr_ref(&raw mut (*p1).current_stack_);
        ControlFlowGraph::ctor(&raw mut (*this).cfg_, &raw mut (*p1).cfg_);
        (*this).current_block_ = (*p1).current_block_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_f0075(
            &raw mut (*this).current_stack_,
            &raw mut (*p1).current_stack_,
        );
        ControlFlowGraph::op_assign(&raw mut (*this).cfg_, &raw mut (*p1).cfg_);
        (*this).current_block_ = (*p1).current_block_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ControlFlowGraph::dtor(&raw mut (*this).cfg_);
        Stack_const_Type_ptr::dtor(&raw mut (*this).current_stack_);
    }

    #[inline]
    pub unsafe fn ctor_Stack_const_Type_ptr(this: *mut Self, input_types: *mut Stack_const_Type_ptr) {
        (*this).current_stack_ = Stack_const_Type_ptr::new_Stack_const_Type_ptr_ref(input_types);
        {
            rt::temp!(t_1, Stack_const_Type_ptr);
            ControlFlowGraph::ctor_Stack_const_Type_ptr(&raw mut (*this).cfg_, {
                Stack_const_Type_ptr::ctor(t_1.p(), &raw const (*this).current_stack_);
                t_1.live()
            });
        }
        (*this).current_block_ = ControlFlowGraph::start(&raw const (*this).cfg_);
    }

    #[inline]
    pub unsafe fn Result_(this: *mut Self) -> *const ControlFlowGraph {
        if !rt::ok!(Self::CurrentBlockIsComplete(this)) {
            ControlFlowGraph::set_end(&raw mut (*this).cfg_, (*this).current_block_);
        }
        Self::OptimizeCfg(this);
        rt::ok!(Self::ComputeInputDefinitions(this));
        &raw const (*this).cfg_
    }

    #[inline]
    pub unsafe fn NewBlock(
        this: *mut Self,
        input_types: *mut optional_Stack_const_Type_ptr,
        is_deferred: bool,
    ) -> *mut Block {
        rt::temp!(t_1, optional_Stack_const_Type_ptr);
        ControlFlowGraph::NewBlock(
            &raw mut (*this).cfg_,
            {
                optional_Stack_const_Type_ptr::ctor(t_1.p(), input_types);
                t_1.live()
            },
            is_deferred,
        )
    }

    #[inline]
    pub unsafe fn CurrentBlockIsComplete(this: *const Self) -> bool {
        rt::ok!(Block::IsComplete((*this).current_block_))
    }

    #[inline]
    pub unsafe fn Emit(this: *mut Self, instruction: *mut Instruction) {
        rt::ok!(Instruction::TypeInstruction(instruction, &raw mut (*this).current_stack_, &raw mut (*this).cfg_));
        Block::Add((*this).current_block_, &mut rt::scoped(Instruction::new(instruction)).0);
    }

    #[inline]
    pub unsafe fn CurrentStack(this: *const Self) -> *const Stack_const_Type_ptr { &raw const (*this).current_stack_ }

    #[inline]
    pub unsafe fn TopRange(this: *const Self, slot_count: usize) -> StackRange {
        Stack_const_Type_ptr::TopRange(Self::CurrentStack(this), slot_count)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssemblerScopedTemporaryBlock {
    pub assembler_: *mut CfgAssembler,
    pub saved_stack_: Stack_const_Type_ptr,
    pub saved_block_: *mut Block,
}

impl rt::Destroy for CfgAssemblerScopedTemporaryBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut CfgAssemblerScopedTemporaryBlock) { CfgAssemblerScopedTemporaryBlock::dtor(this) }
}

impl CfgAssemblerScopedTemporaryBlock {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CfgAssembler, block: *mut Block) {
        (*this).assembler_ = assembler;
        (*this).saved_stack_ = Stack_const_Type_ptr::new();
        (*this).saved_block_ = block;
        Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_7d576(
            &raw mut (*this).saved_stack_,
            Block::InputTypes(block),
        );
        swap_Block_ptr(&raw mut (*this).saved_block_, &raw mut (*assembler).current_block_);
        swap_Stack_const_Type_ptr(&raw mut (*this).saved_stack_, &raw mut (*assembler).current_stack_);
        ControlFlowGraph::PlaceBlock(&raw mut (*assembler).cfg_, block);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        swap_Block_ptr(&raw mut (*this).saved_block_, &raw mut (*(*this).assembler_).current_block_);
        swap_Stack_const_Type_ptr(&raw mut (*this).saved_stack_, &raw mut (*(*this).assembler_).current_stack_);
        Stack_const_Type_ptr::dtor(&raw mut (*this).saved_stack_);
    }
}
