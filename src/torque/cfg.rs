// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cfg.cc, src/torque/cfg.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::comparison::__Cr_op_eq_T_nullopt_t_129_e9f71;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_vector_const_Type_ptr_0,
    optional_Stack_DefinitionLocation, optional_Stack_const_Type_ptr,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_Block_ptr_27b0a, vector_ElementOfImplCorpusType, vector_Instruction, vector_const_Type_ptr,
};
use crate::lib::list::list_Block;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::remove_if::remove_if___wrap_iter_Block_ptr_ptr_Lambda;
use crate::src::torque::copies::lib::__utility::swap::swap_Stack_const_Type_ptr;
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, DefinitionLocation, DeleteRangeInstruction, GotoInstruction, Instruction,
    InstructionBase_vtable, PeekInstruction, PokeInstruction, PrintErrorInstruction, abort_instruction_kind,
};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{LowerType, Type, Type_vtable, op_shl};
use crate::src::torque::utils::{
    BottomOffset, PrintCommaSeparatedList_vector_const_Type_ptr, ReportError_string, Stack, StackRange,
    Worklist_Block_ptr,
};
use rt::offset_of;

impl Block {
    pub unsafe fn SetInputTypes(this: *mut Self, input_types: *const Stack<*const Type>) {
        if !optional_Stack_const_Type_ptr::__Cr_to_bool_const_a5a8d(&raw const (*this).input_types_) {
            optional_Stack_const_Type_ptr::__Cr_op_assign_T_444_4c70f(&raw mut (*this).input_types_, input_types);
            return;
        } else if Stack::<*const Type>::op_eq_Stack_const_Type_ptr_ref(
            optional_Stack_const_Type_ptr::__Cr_op_deref_6c06b(&raw mut (*this).input_types_),
            input_types,
        ) {
            return;
        }
        let mut merged_types: Stack<*const Type> = Stack::<*const Type>::new();
        let _merged_types = rt::guard(&raw mut merged_types);
        let mut widened = false;
        let mut c2_iterator: *const *const Type = Stack::<*const Type>::begin_const(input_types);
        let range_1: *mut Stack<*const Type> =
            optional_Stack_const_Type_ptr::__Cr_op_deref_6c06b(&raw mut (*this).input_types_);
        for c1 in rt::values(Stack::<*const Type>::begin(range_1), Stack::<*const Type>::end(range_1)) {
            let merged_type: *const Type = rt::ok!(TypeOracle::GetUnionType_Type_ptr(c1, *c2_iterator));
            c2_iterator = c2_iterator.add(1);
            if !((**(merged_type as *const *const Type_vtable)).IsSubtypeOf)(merged_type, c1) {
                widened = true;
            }
            Stack::<*const Type>::Push_Type_ptr(&raw mut merged_types, merged_type);
        }
        if Stack::<*const Type>::Size(&raw const merged_types)
            == Stack::<*const Type>::Size(optional_Stack_const_Type_ptr::__Cr_op_arrow_85e75(
                &raw mut (*this).input_types_,
            ))
        {
            if widened {
                optional_Stack_const_Type_ptr::op_assign_Stack_const_Type_ptr_ref_0(
                    &raw mut (*this).input_types_,
                    &raw mut merged_types,
                );
                rt::ok!(Self::Retype(this));
            }
            return;
        }
        rt::local!(error, stringstream);
        stringstream::ctor(error);
        let _error = rt::guard(error);
        op_shl_char_traits_i8_i8_ptr(
            (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"incompatible types at branch:\n".as_ptr(),
        );
        let mut i = Stack::<*const Type>::Size(optional_Stack_const_Type_ptr::__Cr_op_arrow_85e75(
            &raw mut (*this).input_types_,
        ))
        .max(Stack::<*const Type>::Size(input_types))
        .wrapping_sub(1) as isize;
        while i >= 0 {
            let mut left: __Cr_optional_15d95<*const Type> = __Cr_optional_15d95::<*const Type>::__Cr_new_686c3();
            let mut right: __Cr_optional_15d95<*const Type> = __Cr_optional_15d95::<*const Type>::__Cr_new_686c3();
            if (i as usize) < Stack::<*const Type>::Size(input_types) {
                left = __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(*Stack::<*const Type>::Peek(
                    input_types,
                    BottomOffset { offset: i as usize },
                ));
            }
            if (i as usize)
                < Stack::<*const Type>::Size(optional_Stack_const_Type_ptr::__Cr_op_arrow_85e75(
                    &raw mut (*this).input_types_,
                ))
            {
                right = __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(*Stack::<*const Type>::Peek(
                    optional_Stack_const_Type_ptr::__Cr_op_arrow_85e75(&raw mut (*this).input_types_),
                    BottomOffset { offset: i as usize },
                ));
            }
            if left.__Cr_to_bool_const_b2e93()
                && right.__Cr_to_bool_const_b2e93()
                && *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut left)
                    == *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut right)
            {
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut left)
                    )),
                    c"\n".as_ptr(),
                );
            } else {
                if left.__Cr_to_bool_const_b2e93() {
                    rt::ok!(op_shl(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut left)
                    ));
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"   =>   ".as_ptr(),
                );
                if right.__Cr_to_bool_const_b2e93() {
                    rt::ok!(op_shl(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut right)
                    ));
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"/*missing*/".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (error as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n".as_ptr(),
                );
            }
            i -= 1;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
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
        Stack::<*const Type>::op_assign(&raw mut (*this).current_stack_, Block::InputTypes(block));
        ControlFlowGraph::PlaceBlock(&raw mut (*this).cfg_, block);
    }

    pub unsafe fn Goto(this: *mut Self, block: *mut Block) {
        if Block::HasInputTypes(block) {
            rt::ok!(Self::DropTo(this, Stack::<*const Type>::AboveTop(Block::InputTypes(block))));
        }
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_GotoInstruction(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
    }

    /// Goto block while keeping {preserved_slots} many slots on the top and
    /// deleting additional the slots below these to match the input type of the
    /// target block.
    /// Returns the StackRange of the preserved slots in the target block.
    pub unsafe fn Goto_usize(this: *mut Self, block: *mut Block, preserved_slots: usize) -> StackRange {
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_DeleteRangeInstruction(
                &mut rt::scoped(DeleteRangeInstruction::new(StackRange::new(
                    Stack::<*const Type>::AboveTop(Block::InputTypes(block)).op_sub(preserved_slots),
                    Stack::<*const Type>::AboveTop(Self::CurrentStack(this)).op_sub(preserved_slots)
                )))
                .0
            ))
            .0
        ));
        let preserved_slot_range: StackRange = Self::TopRange(this, preserved_slots);
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_GotoInstruction(&mut rt::scoped(GotoInstruction::new(block)).0)).0
        ));
        preserved_slot_range
    }

    /// The condition must be of type bool and on the top of stack. It is removed
    /// from the stack before branching.
    pub unsafe fn Branch(this: *mut Self, if_true: *mut Block, if_false: *mut Block) {
        rt::ok!(Self::Emit(
            this,
            &mut rt::scoped(Instruction::new_BranchInstruction(
                &mut rt::scoped(BranchInstruction::new_Block_ptr(if_true, if_false)).0
            ))
            .0
        ));
    }

    /// Delete the specified range of slots, moving upper slots to fill the gap.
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
            StackRange::new(new_level, Stack::<*const Type>::AboveTop(Self::CurrentStack(this)))
        ));
    }

    pub unsafe fn Peek(this: *mut Self, range: StackRange, mut type_: __Cr_optional_15d95<*const Type>) -> StackRange {
        let mut lowered_types: vector_const_Type_ptr = vector_const_Type_ptr::new();
        let _lowered_types = rt::guard(&raw mut lowered_types);
        if type_.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(&raw mut lowered_types, {
                    rt::ok!(LowerType(
                        t_1.p(),
                        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut type_)
                    ));
                    t_1.live()
                });
            }
        }
        for i in 0..range.Size() {
            rt::ok!(Self::Emit(
                this,
                &mut rt::scoped(Instruction::new_PeekInstruction(
                    &mut rt::scoped(PeekInstruction::new_BottomOffset(
                        range.begin().op_add(i),
                        if type_.__Cr_to_bool_const_b2e93() {
                            __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(*vector_const_Type_ptr::op_index(
                                &raw mut lowered_types,
                                i,
                            ))
                        } else {
                            __Cr_optional_15d95::<*const Type>::__Cr_new_686c3()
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
        mut type_: __Cr_optional_15d95<*const Type>,
    ) {
        let mut lowered_types: vector_const_Type_ptr = vector_const_Type_ptr::new();
        let _lowered_types = rt::guard(&raw mut lowered_types);
        if type_.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(&raw mut lowered_types, {
                    rt::ok!(LowerType(
                        t_1.p(),
                        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut type_)
                    ));
                    t_1.live()
                });
            }
        }
        let mut i = origin.Size().wrapping_sub(1) as isize;
        while i >= 0 {
            rt::ok!(Self::Emit(
                this,
                &mut rt::scoped(Instruction::new_PokeInstruction(
                    &mut rt::scoped(PokeInstruction::new_BottomOffset(
                        destination.begin().op_add(i as usize),
                        if type_.__Cr_to_bool_const_b2e93() {
                            __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(*vector_const_Type_ptr::op_index(
                                &raw mut lowered_types,
                                i as usize,
                            ))
                        } else {
                            __Cr_optional_15d95::<*const Type>::__Cr_new_686c3()
                        }
                    ))
                    .0
                ))
                .0
            ));
            i -= 1;
        }
    }

    pub unsafe fn Print(this: *mut Self, s: *mut basic_string<i8>) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, PrintErrorInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_PrintErrorInstruction({
                    PrintErrorInstruction::ctor(t_1.p(), {
                        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), s);
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }

    pub unsafe fn AssertionFailure(this: *mut Self, message: *mut basic_string<i8>) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kAssertionFailure, {
                        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), message);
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
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kUnreachable, {
                        <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, AbortInstruction);
            rt::temp!(t_3, Instruction);
            Self::Emit(this, {
                *t_3.p() = Instruction::new_AbortInstruction({
                    AbortInstruction::ctor_Kind(t_1.p(), abort_instruction_kind::kDebugBreak, {
                        <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    });
                    t_1.live()
                });
                t_3.live()
            });
        }
    }
}

pub unsafe fn CountBlockPredecessors(ret: *mut vector_ElementOfImplCorpusType, cfg: *const ControlFlowGraph) {
    vector_ElementOfImplCorpusType::ctor_usize_usize_ref(ret, ControlFlowGraph::NumberOfBlockIds(cfg), &0);
    let _count = rt::guard(ret);
    *vector_ElementOfImplCorpusType::op_index(ret, Block::id(ControlFlowGraph::start(cfg))) = 1;
    let range_1: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks(cfg);
    let mut begin_1: __wrap_iter<*const *mut Block> = __Cr_vector_Block_ptr_27b0a::begin_const(range_1);
    let end_1: __wrap_iter<*const *mut Block> = __Cr_vector_Block_ptr_27b0a::end_const(range_1);
    while !__Cr_op_eq_T_T_1f82b::<*mut Block>(begin_1, end_1) {
        {
            let block = *begin_1.op_deref() as *const Block;
            let mut successors: __Cr_vector_Block_ptr_27b0a = __Cr_vector_Block_ptr_27b0a::new();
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
                __Cr_vector_Block_ptr_27b0a::begin(&raw mut successors).__i_,
                __Cr_vector_Block_ptr_27b0a::end(&raw mut successors).__i_,
            ) {
                let p_2 = vector_ElementOfImplCorpusType::op_index(ret, Block::id(successor));
                *p_2 = (*p_2).wrapping_add(1);
            }
        }
        __wrap_iter::<*const *mut Block>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    core::mem::forget(_count);
}

impl CfgAssembler {
    pub unsafe fn OptimizeCfg(this: *mut Self) {
        rt::local!(predecessor_count, vector_ElementOfImplCorpusType);
        CountBlockPredecessors(predecessor_count, &raw const (*this).cfg_);
        let _predecessor_count = rt::guard(predecessor_count);
        let range_1: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks(&raw const (*this).cfg_);
        for block in rt::values(
            __Cr_vector_Block_ptr_27b0a::begin_const(range_1).__i_,
            __Cr_vector_Block_ptr_27b0a::end_const(range_1).__i_,
        ) {
            if ControlFlowGraph::end(&raw const (*this).cfg_).__Cr_to_bool_const_b2e93()
                && *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_cb595(&mut ControlFlowGraph::end(
                    &raw const (*this).cfg_,
                )) == block
            {
                continue;
            }
            if *vector_ElementOfImplCorpusType::op_index(predecessor_count, Block::id(block)) == 0 {
                continue;
            }
            while !vector_Instruction::empty(Block::instructions(block)) {
                let instruction = vector_Instruction::back(Block::instructions(block)) as *const Instruction;
                if !Instruction::Is_GotoInstruction(instruction) {
                    break;
                }
                let destination = (*Instruction::Cast::<GotoInstruction>(instruction)).destination;
                if destination == block {
                    break;
                }
                if ControlFlowGraph::end(&raw const (*this).cfg_).__Cr_to_bool_const_b2e93()
                    && *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_cb595(&mut ControlFlowGraph::end(
                        &raw const (*this).cfg_,
                    )) == destination
                {
                    break;
                }
                if *vector_ElementOfImplCorpusType::op_index(predecessor_count, Block::id(destination)) != 1 {
                    break;
                }
                vector_Instruction::__Cr_pop_back_1d285(Block::instructions(block));
                vector_Instruction::insert___wrap_iter_Instruction_ptr_0(
                    Block::instructions(block),
                    __wrap_iter::<*const Instruction>::new_T_56(vector_Instruction::end(Block::instructions(block))),
                    vector_Instruction::begin(Block::instructions(destination)),
                    vector_Instruction::end(Block::instructions(destination)),
                );
                let p_1 = vector_ElementOfImplCorpusType::op_index(predecessor_count, Block::id(destination));
                *p_1 = (*p_1).wrapping_sub(1);
            }
        }
        ControlFlowGraph::UnplaceBlockIf_Lambda(
            &raw mut (*this).cfg_,
            &mut CfgAssembler_OptimizeCfg_Lambda { predecessor_count },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler_OptimizeCfg_Lambda {
    pub predecessor_count: *mut vector_ElementOfImplCorpusType,
}

impl CfgAssembler_OptimizeCfg_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, b: *mut Block) -> bool {
        *vector_ElementOfImplCorpusType::op_index((*this).predecessor_count, Block::id(b)) == 0
    }
}

impl CfgAssembler {
    pub unsafe fn ComputeInputDefinitions(this: *mut Self) {
        let mut worklist: Worklist_Block_ptr = Worklist_Block_ptr::new();
        let _worklist = rt::guard(&raw mut worklist);
        // Setup start block.
        let mut parameter_defs: Stack<DefinitionLocation> = Stack::<DefinitionLocation>::new();
        let _parameter_defs = rt::guard(&raw mut parameter_defs);
        let mut i: usize = 0;
        while i < ControlFlowGraph::ParameterCount(&raw const (*this).cfg_) {
            Stack::<DefinitionLocation>::Push_DefinitionLocation(
                &raw mut parameter_defs,
                DefinitionLocation::Parameter(i),
            );
            i += 1;
        }
        Block::MergeInputDefinitions(
            ControlFlowGraph::start(&raw const (*this).cfg_),
            &raw const parameter_defs,
            &raw mut worklist,
        );
        // Run fixpoint algorithm.
        while !Worklist_Block_ptr::IsEmpty(&raw const worklist) {
            let block: *mut Block = Worklist_Block_ptr::Dequeue(&raw mut worklist);
            rt::local!(definitions, Stack<DefinitionLocation>);
            Stack::<DefinitionLocation>::ctor(definitions, Block::InputDefinitions(block));
            let _definitions = rt::guard(definitions);
            // Propagate through block's instructions.
            let range_1: *mut vector_Instruction = Block::instructions(block);
            for instruction in rt::each(vector_Instruction::begin(range_1).__i_, vector_Instruction::end(range_1).__i_)
            {
                rt::ok!(Instruction::RecomputeDefinitionLocations(instruction, definitions, &raw mut worklist));
            }
        }
        let range_2: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks(&raw const (*this).cfg_);
        for block in rt::values(
            __Cr_vector_Block_ptr_27b0a::begin_const(range_2).__i_,
            __Cr_vector_Block_ptr_27b0a::end_const(range_2).__i_,
        ) {}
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
        optional_Stack_DefinitionLocation::__Cr_dtor_e3323(&raw mut (*this).input_definitions_);
        optional_Stack_const_Type_ptr::__Cr_dtor_e3323(&raw mut (*this).input_types_);
        vector_Instruction::__Cr_dtor_84448(&raw mut (*this).instructions_);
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

        optional_Stack_const_Type_ptr::ctor_optional_Stack_const_Type_ptr_ref(
            &raw mut (*this).input_types_,
            input_types,
        );

        (*this).input_definitions_ = optional_Stack_DefinitionLocation::__Cr_new_5e35f();
        (*this).id_ = id;
        (*this).is_deferred_ = is_deferred;
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, instruction: *mut Instruction) {
        vector_Instruction::push_back_Instruction_ref(&raw mut (*this).instructions_, instruction);
    }

    #[inline]
    pub unsafe fn HasInputTypes(this: *const Self) -> bool {
        !__Cr_op_eq_T_nullopt_t_129_e9f71::<Stack<*const Type>>(&raw const (*this).input_types_, nullopt)
    }

    #[inline]
    pub unsafe fn InputTypes(this: *const Self) -> *const Stack<*const Type> {
        optional_Stack_const_Type_ptr::__Cr_op_deref_const_09ebd(&raw const (*this).input_types_)
    }

    #[inline]
    pub unsafe fn Retype(this: *mut Self) {
        rt::local!(current_stack, Stack<*const Type>);
        Stack::<*const Type>::ctor(current_stack, Self::InputTypes(this));
        let _current_stack = rt::guard(current_stack);
        let range_1: *mut vector_Instruction = Self::instructions(this);
        for instruction in rt::each(vector_Instruction::begin(range_1).__i_, vector_Instruction::end(range_1).__i_) {
            rt::ok!(Instruction::TypeInstruction(instruction, current_stack, (*this).cfg_));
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
        input_definitions: *const Stack<DefinitionLocation>,
        worklist: *mut Worklist_Block_ptr,
    ) {
        if !optional_Stack_DefinitionLocation::__Cr_to_bool_const_a5a8d(&raw const (*this).input_definitions_) {
            optional_Stack_DefinitionLocation::__Cr_op_assign_T_444_4c70f(
                &raw mut (*this).input_definitions_,
                input_definitions,
            );
            if !worklist.is_null() {
                Worklist_Block_ptr::Enqueue(worklist, this);
            }
            return;
        }
        let mut changed = false;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<DefinitionLocation>::AboveTop(input_definitions)) {
            'next: {
                let current: *const DefinitionLocation = Stack::<DefinitionLocation>::Peek(
                    optional_Stack_DefinitionLocation::__Cr_op_arrow_85e75(&raw mut (*this).input_definitions_),
                    i,
                );
                let input: *const DefinitionLocation = Stack::<DefinitionLocation>::Peek(input_definitions, i);
                if DefinitionLocation::op_eq(current, input) {
                    break 'next;
                }
                if DefinitionLocation::op_eq(current, &DefinitionLocation::Phi(this, i.offset)) {
                    break 'next;
                }
                Stack::<DefinitionLocation>::Poke(
                    optional_Stack_DefinitionLocation::__Cr_op_arrow_85e75(&raw mut (*this).input_definitions_),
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
        !__Cr_op_eq_T_nullopt_t_129_e9f71::<Stack<DefinitionLocation>>(&raw const (*this).input_definitions_, nullopt)
    }

    #[inline]
    pub unsafe fn InputDefinitions(this: *const Self) -> *const Stack<DefinitionLocation> {
        optional_Stack_DefinitionLocation::__Cr_op_deref_const_09ebd(&raw const (*this).input_definitions_)
    }

    #[inline]
    pub unsafe fn IsDead(this: *const Self) -> bool { !Self::HasInputDefinitions(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowGraph {
    pub blocks_: list_Block,
    pub start_: *mut Block,
    pub placed_blocks_: __Cr_vector_Block_ptr_27b0a,
    pub end_: __Cr_optional_15d95<*mut Block>,
    pub return_type_: __Cr_optional_695cf<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>,
    pub next_block_id_: usize,
}

impl rt::Destroy for ControlFlowGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlFlowGraph) { ControlFlowGraph::dtor(this) }
}

impl ControlFlowGraph {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        list_Block::__Cr_ctor_T_4486f(&raw mut (*this).blocks_, &raw mut (*p1).blocks_);
        (*this).start_ = (*p1).start_;
        (*this).placed_blocks_ = __Cr_vector_Block_ptr_27b0a::__Cr_new_T_8c437(&raw mut (*p1).placed_blocks_);
        (*this).end_ = (*p1).end_;
        __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_ctor_T_bdea5(
            &raw mut (*this).return_type_,
            &raw mut (*p1).return_type_,
        );
        (*this).next_block_id_ = (*p1).next_block_id_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        list_Block::op_assign(&raw mut (*this).blocks_, &raw mut (*p1).blocks_);
        (*this).start_ = (*p1).start_;
        __Cr_vector_Block_ptr_27b0a::__Cr_op_assign_T_b4737(
            &raw mut (*this).placed_blocks_,
            &raw mut (*p1).placed_blocks_,
        );
        (*this).end_ = (*p1).end_;
        __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::op_assign_optional_vector_const_Type_ptr_ref(&raw mut (*this).return_type_, &raw mut (*p1).return_type_);
        (*this).next_block_id_ = (*p1).next_block_id_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_dtor_79b1d(
            &raw mut (*this).return_type_,
        );
        __Cr_vector_Block_ptr_27b0a::__Cr_dtor_29b11(&raw mut (*this).placed_blocks_);
        list_Block::__Cr_dtor_95954(&raw mut (*this).blocks_);
    }

    #[inline]
    pub unsafe fn ctor_Stack_const_Type_ptr(this: *mut Self, input_types: *mut Stack<*const Type>) {
        list_Block::ctor(&raw mut (*this).blocks_);

        (*this).placed_blocks_ = __Cr_vector_Block_ptr_27b0a::new();

        (*this).end_ = __Cr_optional_15d95::<*mut Block>::__Cr_new_192e9();
        (*this).return_type_ =
            __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_new_5e35f(
            );

        (*this).next_block_id_ = 0;
        (*this).start_ = Self::NewBlock(
            this,
            &mut rt::scoped(optional_Stack_const_Type_ptr::__Cr_new_T_389_860bb(input_types)).0,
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
        __Cr_vector_Block_ptr_27b0a::__Cr_push_back_T_dbd19(&raw mut (*this).placed_blocks_, block);
    }

    #[inline]
    pub unsafe fn UnplaceBlockIf_Lambda(this: *mut Self, predicate: *mut CfgAssembler_OptimizeCfg_Lambda) {
        let newEnd: __wrap_iter<*mut *mut Block> = remove_if___wrap_iter_Block_ptr_ptr_Lambda(
            __Cr_vector_Block_ptr_27b0a::begin(&raw mut (*this).placed_blocks_),
            __Cr_vector_Block_ptr_27b0a::end(&raw mut (*this).placed_blocks_),
            *predicate,
        );
        __Cr_vector_Block_ptr_27b0a::erase___wrap_iter_const_Block_ptr_ptr(
            &raw mut (*this).placed_blocks_,
            __wrap_iter::<*const *mut Block>::new_T_56(newEnd),
            __wrap_iter::<*const *mut Block>::new_T_56(__Cr_vector_Block_ptr_27b0a::end(
                &raw mut (*this).placed_blocks_,
            )),
        );
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Block { (*this).start_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_optional_15d95<*mut Block> { (*this).end_ }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *mut Block) {
        (*this).end_ = __Cr_optional_15d95::<*mut Block>::__Cr_new_T_389_124fd(end);
    }

    #[inline]
    pub unsafe fn SetReturnType(this: *mut Self, t: *mut vector_const_Type_ptr) {
        if !__Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).return_type_) {
            __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::op_assign_vector_const_Type_ptr_ref_0(&raw mut (*this).return_type_, t);
            return;
        }
        if !op_eq_const_Type_ptr_2185(t, __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_op_deref_6c06b(&raw mut (*this).return_type_)) {
            rt::local!(message, stringstream);
            stringstream::ctor(message);
            let _message = rt::guard(message);
            op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"expected return type ".as_ptr());
            rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr((message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, __Cr_optional_695cf::<vector_const_Type_ptr, __optional_move_base_vector_const_Type_ptr_0>::__Cr_op_deref_6c06b(&raw mut (*this).return_type_)));
            op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c" instead of ".as_ptr());
            rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr((message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, t));
            {
                rt::temp!(t_1, basic_string<i8>);
                { ReportError_string({
                    stringstream::str__const(t_1.p(), message);
                    t_1.live()
                }); return rt::nothing() }
            }
        }
    }

    #[inline]
    pub unsafe fn blocks(this: *const Self) -> *const __Cr_vector_Block_ptr_27b0a { &raw const (*this).placed_blocks_ }

    #[inline]
    pub unsafe fn NumberOfBlockIds(this: *const Self) -> usize { (*this).next_block_id_ }

    #[inline]
    pub unsafe fn ParameterCount(this: *const Self) -> usize {
        if !(*this).start_.is_null() { Stack::<*const Type>::Size(Block::InputTypes((*this).start_)) } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssembler {
    pub current_stack_: Stack<*const Type>,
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
        (*this).current_stack_ = Stack::<*const Type>::new_T(&raw mut (*p1).current_stack_);
        ControlFlowGraph::ctor(&raw mut (*this).cfg_, &raw mut (*p1).cfg_);
        (*this).current_block_ = (*p1).current_block_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Stack::<*const Type>::op_assign_Stack_const_Type_ptr_ref(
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
        Stack::<*const Type>::torque_dtor_5c787(&raw mut (*this).current_stack_);
    }

    #[inline]
    pub unsafe fn ctor_Stack_const_Type_ptr(this: *mut Self, input_types: *mut Stack<*const Type>) {
        (*this).current_stack_ = Stack::<*const Type>::new_T(input_types);

        {
            rt::temp!(t_1, Stack<*const Type>);
            ControlFlowGraph::ctor_Stack_const_Type_ptr(&raw mut (*this).cfg_, {
                Stack::<*const Type>::ctor(t_1.p(), &raw const (*this).current_stack_);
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
                optional_Stack_const_Type_ptr::ctor_optional_Stack_const_Type_ptr_ref(t_1.p(), input_types);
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
    pub unsafe fn CurrentStack(this: *const Self) -> *const Stack<*const Type> { &raw const (*this).current_stack_ }

    #[inline]
    pub unsafe fn TopRange(this: *const Self, slot_count: usize) -> StackRange {
        Stack::<*const Type>::TopRange(Self::CurrentStack(this), slot_count)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CfgAssemblerScopedTemporaryBlock {
    pub assembler_: *mut CfgAssembler,
    pub saved_stack_: Stack<*const Type>,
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
        (*this).saved_stack_ = Stack::<*const Type>::new();

        (*this).saved_block_ = block;
        Stack::<*const Type>::op_assign(&raw mut (*this).saved_stack_, Block::InputTypes(block));
        __Cr_swap_T_T_41_4e003::<*mut Block>(&raw mut (*this).saved_block_, &raw mut (*assembler).current_block_);
        swap_Stack_const_Type_ptr(&raw mut (*this).saved_stack_, &raw mut (*assembler).current_stack_);
        ControlFlowGraph::PlaceBlock(&raw mut (*assembler).cfg_, block);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut Block>(
            &raw mut (*this).saved_block_,
            &raw mut (*(*this).assembler_).current_block_,
        );
        swap_Stack_const_Type_ptr(&raw mut (*this).saved_stack_, &raw mut (*(*this).assembler_).current_stack_);
        Stack::<*const Type>::torque_dtor_5c787(&raw mut (*this).saved_stack_);
    }
}
