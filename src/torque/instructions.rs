// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instructions.cc, src/torque/instructions.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::lib::optional::{NULLOPT, eq_x_2, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_str, basic_string};
use crate::lib::vector::{VectorDefinitionLocation, VectorStringAllocator};
use crate::src::base::contextual::ContextualVariable;
use crate::src::compiler::backend::move_optimizer::Lt;
#[cfg(feature = "torque_base")]
use crate::lib::memory::UniquePtrInstructionBase;
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorBlockPtrAllocator_2, VectorLabelDeclaration, VectorTypePtrAllocator};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::{Block, ControlFlowGraph};
#[cfg(feature = "torque_base")]
use crate::src::torque::constants::FieldSynchronization;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::vector::eq;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Builtin, Callable, Intrinsic, Macro, NamespaceConstant, RuntimeFunction, Value};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, position_as_string};
#[cfg(feature = "torque_base")]
use crate::src::torque::type_oracle::TypeOracle;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    BitField, BuiltinPointerType, TopType, Type, TypeBase, TypeVtable, lower_parameter_types,
    lower_parameter_types_parameter_types, lower_type, print_type,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{
    BottomOffset, Stack, StackRange, Worklist, print_bottom_offset, print_comma_separated_list_list,
    print_comma_separated_list_list_type, print_comma_separated_list_string, print_stack_range, report_error,
    report_error_i8, report_error_type, string_literal_quote,
};
use rt::offset_of;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionKind {
    PeekInstruction,
    PokeInstruction,
    DeleteRangeInstruction,
    PushUninitializedInstruction,
    PushBuiltinPointerInstruction,
    LoadReferenceInstruction,
    StoreReferenceInstruction,
    LoadBitFieldInstruction,
    StoreBitFieldInstruction,
    CallCsaMacroInstruction,
    CallIntrinsicInstruction,
    NamespaceConstantInstruction,
    CallCsaMacroAndBranchInstruction,
    CallBuiltinInstruction,
    CallRuntimeInstruction,
    CallBuiltinPointerInstruction,
    BranchInstruction,
    ConstexprBranchInstruction,
    GotoInstruction,
    GotoExternalInstruction,
    MakeLazyNodeInstruction,
    ReturnInstruction,
    PrintErrorInstruction,
    AbortInstruction,
    UnsafeCastInstruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefinitionLocation {
    pub kind: DefinitionLocationKind,
    pub location: *const rt::c_void,
    pub index: usize,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefinitionLocationKind {
    Invalid,
    Parameter,
    Phi,
    Instruction,
}

impl DefinitionLocation {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { kind: DefinitionLocationKind::Invalid, location: std::ptr::null::<rt::c_void>(), index: 0 }
    }

    #[inline]
    pub unsafe fn parameter(index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Parameter, std::ptr::null::<rt::c_void>(), index)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn phi(block: *const Block, index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Phi, block as *const rt::c_void, index)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn instruction(instruction: *const InstructionBase, index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Instruction, instruction as *const rt::c_void, index)
    }

    #[inline]
    pub unsafe fn is_parameter(this: *const Self) -> bool { matches!((*this).kind, DefinitionLocationKind::Parameter) }

    #[inline]
    pub unsafe fn is_phi(this: *const Self) -> bool { matches!((*this).kind, DefinitionLocationKind::Phi) }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn get_phi_block(this: *const Self) -> *const Block { (*this).location as *const Block }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn is_phi_from_block(this: *const Self, block: *const Block) -> bool {
        Self::is_phi(this) && Self::get_phi_block(this) == block
    }

    #[inline]
    pub unsafe fn get_phi_index(this: *const Self) -> usize { (*this).index }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).kind != (*other).kind {
            return false;
        }
        if (*this).location != (*other).location {
            return false;
        }
        (*this).index == (*other).index
    }

    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        if (*this).kind != (*other).kind {
            return ((*this).kind as i32) < (*other).kind as i32;
        }
        if (*this).location != (*other).location {
            return (*this).location < (*other).location;
        }
        (*this).index < (*other).index
    }

    #[inline]
    pub unsafe fn with_kind(kind: DefinitionLocationKind, location: *const rt::c_void, index: usize) -> Self {
        Self { kind, location, index }
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for DefinitionLocation {
    #[inline(always)]
    unsafe fn new() -> Self { DefinitionLocation::new() }
}

impl Lt for DefinitionLocation {
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool { DefinitionLocation::lt(this, other) }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBase {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
}

#[cfg(feature = "torque_base")]
impl InstructionBase {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { vptr: &raw const INSTRUCTION_BASE_VTABLE.0.0.slots as *const rt::Table, pos: (*p1).pos }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const INSTRUCTION_BASE_VTABLE.0.0.slots as *const rt::Table,
            pos: *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {}
}

pub static INSTRUCTION_BASE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque15InstructionBaseE"));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBaseVtable {
    pub clone: unsafe fn(*const InstructionBase) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut InstructionBase, *const InstructionBase),
    pub destroy: unsafe fn(*mut InstructionBase),
    pub delete: unsafe fn(*mut InstructionBase),
    pub type_instruction: unsafe fn(*const InstructionBase, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const InstructionBase, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const InstructionBase) -> bool,
    pub append_successor_blocks: unsafe fn(*const InstructionBase, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for InstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionBase) { InstructionBase::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static INSTRUCTION_BASE_VTABLE: rt::Const<(rt::VTable<InstructionBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INSTRUCTION_BASE_TYPE_INFO.p(),
    slots: InstructionBaseVtable {
        clone: |p0| rt::pure_virtual(),
        assign: |p0, p1| rt::pure_virtual(),
        destroy: InstructionBase::destroy,
        delete: |p0| unsafe {
            InstructionBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: |p0, p1, p2| rt::pure_virtual(),
        recompute_definition_locations: |p0, p1, p2| rt::pure_virtual(),
        is_block_terminator: InstructionBase::is_block_terminator,
        append_successor_blocks: InstructionBase::append_successor_blocks,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub kind: InstructionKind,
    pub instruction: UniquePtrInstructionBase,
}

#[cfg(feature = "torque_base")]
impl Instruction {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrInstructionBase::destroy::<(), (), ()>(&raw mut (*this).instruction);
    }
}

#[cfg(feature = "torque_base")]
impl Destroy<(), (), (), 0, 0, 0> for Instruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Instruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
impl Instruction {
    #[inline]
    pub unsafe fn new_2<T: Copy>(instr: *mut T) -> Self
    where
        T: KKind_2 + ConstructMove,
    {
        Self {
            kind: *<T as KKind_2>::value().p(),
            instruction: UniquePtrInstructionBase::with_p({
                let p = rt::operator_new(size_of::<T>()) as *mut T;

                <T as ConstructMove>::construct_move(p, instr);
                p
            } as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new<T: Copy>(instr: *mut T) -> Self
    where
        T: KKind + NewMove,
    {
        Self {
            kind: *<T as KKind>::value().p(),
            instruction: UniquePtrInstructionBase::with_p(rt::new_at(
                rt::operator_new(size_of::<T>()) as *mut T,
                <T as NewMove>::new_move(instr),
            ) as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(this: *const Self) -> *const T { (*this).instruction.deref() as *const T }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            kind: (*other).kind,
            instruction: {
                let object = (*other).instruction.arrow() as *const InstructionBase;
                ((**(object as *const *const InstructionBaseVtable)).clone)(object)
            },
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if (*this).kind == (*other).kind {
            let object = (*this).instruction.arrow();
            ((**(object as *const *const InstructionBaseVtable)).assign)(object, (*other).instruction.deref());
        } else {
            (*this).kind = (*other).kind;
            UniquePtrInstructionBase::assign_move::<(), ()>(
                &raw mut (*this).instruction,
                &mut rt::scoped({
                    let object = (*other).instruction.arrow() as *const InstructionBase;
                    ((**(object as *const *const InstructionBaseVtable)).clone)(object)
                })
                .0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> InstructionKind { (*this).kind }

    #[inline]
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let object = (*this).instruction.arrow() as *const InstructionBase;
        rt::ok!(((**(object as *const *const InstructionBaseVtable)).type_instruction)(object, stack, cfg));
    }

    #[inline]
    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        let object = (*this).instruction.arrow() as *const InstructionBase;
        rt::ok!(((**(object as *const *const InstructionBaseVtable)).recompute_definition_locations)(
            object, locations, worklist
        ));
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const InstructionBase { (*this).instruction.get() }
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for Instruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut Instruction) { Instruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
impl AssignMove<*const Instruction, (), ()> for Instruction {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *const Self) -> *mut Self { Instruction::assign(this, other) }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional<*const Type>,
}

#[cfg(feature = "torque_base")]
impl PeekInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(p1 as *const InstructionBase),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PEEK_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub trait NewMove: Sized {
    unsafe fn new_move(p1: *mut Self) -> Self;
}

#[cfg(feature = "torque_base")]
impl PeekInstruction {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PEEK_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_peek_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).slot = (*p1).slot;
        (*this).widened_type = (*p1).widened_type;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for PeekInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { PeekInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl PeekInstruction {
    #[inline]
    pub unsafe fn new(slot: BottomOffset, widened_type: optional<*const Type>) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.base.vptr = &raw const PEEK_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static PEEK_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15PeekInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstructionVtable {
    pub clone: unsafe fn(*const PeekInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut PeekInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PeekInstruction),
    pub delete: unsafe fn(*mut PeekInstruction),
    pub type_instruction: unsafe fn(*const PeekInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PeekInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PeekInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PeekInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for PeekInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PeekInstruction) { PeekInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static PEEK_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PeekInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PEEK_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: PeekInstructionVtable {
        clone: PeekInstruction::clone,
        assign: PeekInstruction::assign,
        destroy: PeekInstruction::destroy,
        delete: |p0| unsafe {
            PeekInstruction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: PeekInstruction::type_instruction,
        recompute_definition_locations: PeekInstruction::recompute_definition_locations,
        is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
        append_successor_blocks: |p0, p1| unsafe {
            InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
        },
    },
},));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_peek_instruction(
    os: *mut basic_ostream,
    instruction: *const PeekInstruction,
) -> *mut basic_ostream {
    print_bottom_offset(print_str(os, c"Peek ".as_ptr()), (*instruction).slot);
    if (*instruction).widened_type.to_bool() {
        rt::ok!(print_type(
            print_str(os, c", ".as_ptr()),
            *optional::<*const Type>::deref(&raw const (*instruction).widened_type)
        ));
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<PeekInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const PeekInstruction) -> Self {
        print_peek_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional<*const Type>,
}

#[cfg(feature = "torque_base")]
impl PokeInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(p1 as *const InstructionBase),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const POKE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const POKE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_poke_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).slot = (*p1).slot;
        (*this).widened_type = (*p1).widened_type;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for PokeInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { PokeInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl PokeInstruction {
    #[inline]
    pub unsafe fn new(slot: BottomOffset, widened_type: optional<*const Type>) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.base.vptr = &raw const POKE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static POKE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15PokeInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstructionVtable {
    pub clone: unsafe fn(*const PokeInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut PokeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PokeInstruction),
    pub delete: unsafe fn(*mut PokeInstruction),
    pub type_instruction: unsafe fn(*const PokeInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PokeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PokeInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PokeInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for PokeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PokeInstruction) { PokeInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static POKE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PokeInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: POKE_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: PokeInstructionVtable {
        clone: PokeInstruction::clone,
        assign: PokeInstruction::assign,
        destroy: PokeInstruction::destroy,
        delete: |p0| unsafe {
            PokeInstruction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: PokeInstruction::type_instruction,
        recompute_definition_locations: PokeInstruction::recompute_definition_locations,
        is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
        append_successor_blocks: |p0, p1| unsafe {
            InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
        },
    },
},));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_poke_instruction(
    os: *mut basic_ostream,
    instruction: *const PokeInstruction,
) -> *mut basic_ostream {
    print_bottom_offset(print_str(os, c"Poke ".as_ptr()), (*instruction).slot);
    if (*instruction).widened_type.to_bool() {
        rt::ok!(print_type(
            print_str(os, c", ".as_ptr()),
            *optional::<*const Type>::deref(&raw const (*instruction).widened_type)
        ));
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<PokeInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const PokeInstruction) -> Self {
        print_poke_instruction(os, instruction)
    }
}

/// Preserve the top {preserved_slots} number of slots, and delete
/// {deleted_slots} number or slots below.
#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstruction {
    pub base: InstructionBase,
    pub range: StackRange,
}

#[cfg(feature = "torque_base")]
impl DeleteRangeInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), range: (*p1).range };
        this.base.vptr = &raw const DELETE_RANGE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), range: (*p1).range };
        this.base.vptr = &raw const DELETE_RANGE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_delete_range_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).range = (*p1).range;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for DeleteRangeInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { DeleteRangeInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl DeleteRangeInstruction {
    #[inline]
    pub unsafe fn new(range: StackRange) -> Self {
        let mut this = Self { base: InstructionBase::new(), range };
        this.base.vptr = &raw const DELETE_RANGE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static DELETE_RANGE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22DeleteRangeInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstructionVtable {
    pub clone: unsafe fn(*const DeleteRangeInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut DeleteRangeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut DeleteRangeInstruction),
    pub delete: unsafe fn(*mut DeleteRangeInstruction),
    pub type_instruction: unsafe fn(*const DeleteRangeInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const DeleteRangeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const DeleteRangeInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const DeleteRangeInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for DeleteRangeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeleteRangeInstruction) { DeleteRangeInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static DELETE_RANGE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<DeleteRangeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DELETE_RANGE_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DeleteRangeInstructionVtable {
            clone: DeleteRangeInstruction::clone,
            assign: DeleteRangeInstruction::assign,
            destroy: DeleteRangeInstruction::destroy,
            delete: |p0| unsafe {
                DeleteRangeInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: DeleteRangeInstruction::type_instruction,
            recompute_definition_locations: DeleteRangeInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_delete_range_instruction(
    os: *mut basic_ostream,
    instruction: *const DeleteRangeInstruction,
) -> *mut basic_ostream {
    print_stack_range(print_str(os, c"DeleteRange ".as_ptr()), (*instruction).range)
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<DeleteRangeInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const DeleteRangeInstruction) -> Self {
        print_delete_range_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
}

#[cfg(feature = "torque_base")]
impl PushUninitializedInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), type_: (*p1).type_ };
        this.base.vptr = &raw const PUSH_UNINITIALIZED_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), type_: (*p1).type_ };
        this.base.vptr = &raw const PUSH_UNINITIALIZED_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_push_uninitialized_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for PushUninitializedInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { PushUninitializedInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl PushUninitializedInstruction {
    #[inline]
    pub unsafe fn new(type_: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.base.vptr = &raw const PUSH_UNINITIALIZED_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static PUSH_UNINITIALIZED_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque28PushUninitializedInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstructionVtable {
    pub clone: unsafe fn(*const PushUninitializedInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut PushUninitializedInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushUninitializedInstruction),
    pub delete: unsafe fn(*mut PushUninitializedInstruction),
    pub type_instruction:
        unsafe fn(*const PushUninitializedInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PushUninitializedInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PushUninitializedInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PushUninitializedInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for PushUninitializedInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushUninitializedInstruction) { PushUninitializedInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static PUSH_UNINITIALIZED_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PushUninitializedInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PUSH_UNINITIALIZED_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PushUninitializedInstructionVtable {
            clone: PushUninitializedInstruction::clone,
            assign: PushUninitializedInstruction::assign,
            destroy: PushUninitializedInstruction::destroy,
            delete: |p0| unsafe {
                PushUninitializedInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: PushUninitializedInstruction::type_instruction,
            recompute_definition_locations: PushUninitializedInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_push_uninitialized_instruction(
    os: *mut basic_ostream,
    instruction: *const PushUninitializedInstruction,
) -> *mut basic_ostream {
    rt::ok!(print_type(print_str(os, c"PushUninitialized ".as_ptr()), (*instruction).type_))
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<PushUninitializedInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const PushUninitializedInstruction) -> Self {
        print_push_uninitialized_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstruction {
    pub base: InstructionBase,
    pub external_name: basic_string<i8>,
    pub type_: *const Type,
}

#[cfg(feature = "torque_base")]
impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).external_name, &raw const (*p1).external_name);
        (*this).type_ = (*p1).type_;
    }
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

#[cfg(feature = "torque_base")]
impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_name, &raw mut (*p1).external_name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn assign_push_builtin_pointer_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).external_name, &raw const (*p1).external_name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).external_name);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for PushBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { PushBuiltinPointerInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn construct(this: *mut Self, external_name: *mut basic_string<i8>, type_: *const Type) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_name, external_name);
        (*this).type_ = type_;
    }
}

pub static PUSH_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque29PushBuiltinPointerInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstructionVtable {
    pub clone: unsafe fn(*const PushBuiltinPointerInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut PushBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub type_instruction:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PushBuiltinPointerInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PushBuiltinPointerInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for PushBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushBuiltinPointerInstruction) { PushBuiltinPointerInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PushBuiltinPointerInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PUSH_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PushBuiltinPointerInstructionVtable {
            clone: PushBuiltinPointerInstruction::clone,
            assign: PushBuiltinPointerInstruction::assign,
            destroy: PushBuiltinPointerInstruction::destroy,
            delete: |p0| unsafe {
                PushBuiltinPointerInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: PushBuiltinPointerInstruction::type_instruction,
            recompute_definition_locations: PushBuiltinPointerInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_push_builtin_pointer_instruction(
    os: *mut basic_ostream,
    instruction: *const PushBuiltinPointerInstruction,
) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    rt::ok!(print_type(
        print_str(
            print_string(print_str(os, c"PushBuiltinPointer ".as_ptr()), {
                string_literal_quote(t.p(), &raw const (*instruction).external_name);
                t.live()
            }),
            c", ".as_ptr()
        ),
        (*instruction).type_
    ))
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<PushBuiltinPointerInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const PushBuiltinPointerInstruction) -> Self {
        print_push_builtin_pointer_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstruction {
    pub base: InstructionBase,
    pub constant: *mut NamespaceConstant,
}

#[cfg(feature = "torque_base")]
impl NamespaceConstantInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), constant: (*p1).constant };
        this.base.vptr = &raw const NAMESPACE_CONSTANT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), constant: (*p1).constant };
        this.base.vptr = &raw const NAMESPACE_CONSTANT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_namespace_constant_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).constant = (*p1).constant;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { NamespaceConstantInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl NamespaceConstantInstruction {
    #[inline]
    pub unsafe fn new(constant: *mut NamespaceConstant) -> Self {
        let mut this = Self { base: InstructionBase::new(), constant };
        this.base.vptr = &raw const NAMESPACE_CONSTANT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static NAMESPACE_CONSTANT_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque28NamespaceConstantInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstructionVtable {
    pub clone: unsafe fn(*const NamespaceConstantInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut NamespaceConstantInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut NamespaceConstantInstruction),
    pub delete: unsafe fn(*mut NamespaceConstantInstruction),
    pub type_instruction:
        unsafe fn(*const NamespaceConstantInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const NamespaceConstantInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const NamespaceConstantInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const NamespaceConstantInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceConstantInstruction) { NamespaceConstantInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static NAMESPACE_CONSTANT_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<NamespaceConstantInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NAMESPACE_CONSTANT_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceConstantInstructionVtable {
            clone: NamespaceConstantInstruction::clone,
            assign: NamespaceConstantInstruction::assign,
            destroy: NamespaceConstantInstruction::destroy,
            delete: |p0| unsafe {
                NamespaceConstantInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: NamespaceConstantInstruction::type_instruction,
            recompute_definition_locations: NamespaceConstantInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
    pub synchronization: FieldSynchronization,
}

#[cfg(feature = "torque_base")]
impl LoadReferenceInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(p1 as *const InstructionBase),
            type_: (*p1).type_,
            synchronization: (*p1).synchronization,
        };
        this.base.vptr = &raw const LOAD_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            type_: (*p1).type_,
            synchronization: (*p1).synchronization,
        };
        this.base.vptr = &raw const LOAD_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_load_reference_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for LoadReferenceInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { LoadReferenceInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl LoadReferenceInstruction {
    #[inline]
    pub unsafe fn new(type_: *const Type, synchronization: FieldSynchronization) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_, synchronization };
        this.base.vptr = &raw const LOAD_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static LOAD_REFERENCE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24LoadReferenceInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstructionVtable {
    pub clone: unsafe fn(*const LoadReferenceInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut LoadReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadReferenceInstruction),
    pub delete: unsafe fn(*mut LoadReferenceInstruction),
    pub type_instruction: unsafe fn(*const LoadReferenceInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const LoadReferenceInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const LoadReferenceInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const LoadReferenceInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for LoadReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadReferenceInstruction) { LoadReferenceInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static LOAD_REFERENCE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<LoadReferenceInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOAD_REFERENCE_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LoadReferenceInstructionVtable {
            clone: LoadReferenceInstruction::clone,
            assign: LoadReferenceInstruction::assign,
            destroy: LoadReferenceInstruction::destroy,
            delete: |p0| unsafe {
                LoadReferenceInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: LoadReferenceInstruction::type_instruction,
            recompute_definition_locations: LoadReferenceInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_load_reference_instruction(
    os: *mut basic_ostream,
    instruction: *const LoadReferenceInstruction,
) -> *mut basic_ostream {
    rt::ok!(print_type(print_str(os, c"LoadReference ".as_ptr()), (*instruction).type_))
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<LoadReferenceInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const LoadReferenceInstruction) -> Self {
        print_load_reference_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
}

#[cfg(feature = "torque_base")]
impl StoreReferenceInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), type_: (*p1).type_ };
        this.base.vptr = &raw const STORE_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), type_: (*p1).type_ };
        this.base.vptr = &raw const STORE_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_store_reference_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for StoreReferenceInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { StoreReferenceInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl StoreReferenceInstruction {
    #[inline]
    pub unsafe fn new(type_: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.base.vptr = &raw const STORE_REFERENCE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static STORE_REFERENCE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque25StoreReferenceInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstructionVtable {
    pub clone: unsafe fn(*const StoreReferenceInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut StoreReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreReferenceInstruction),
    pub delete: unsafe fn(*mut StoreReferenceInstruction),
    pub type_instruction: unsafe fn(*const StoreReferenceInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const StoreReferenceInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const StoreReferenceInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const StoreReferenceInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for StoreReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreReferenceInstruction) { StoreReferenceInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static STORE_REFERENCE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<StoreReferenceInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STORE_REFERENCE_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StoreReferenceInstructionVtable {
            clone: StoreReferenceInstruction::clone,
            assign: StoreReferenceInstruction::assign,
            destroy: StoreReferenceInstruction::destroy,
            delete: |p0| unsafe {
                StoreReferenceInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: StoreReferenceInstruction::type_instruction,
            recompute_definition_locations: StoreReferenceInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_store_reference_instruction(
    os: *mut basic_ostream,
    instruction: *const StoreReferenceInstruction,
) -> *mut basic_ostream {
    rt::ok!(print_type(print_str(os, c"StoreReference ".as_ptr()), (*instruction).type_))
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<StoreReferenceInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const StoreReferenceInstruction) -> Self {
        print_store_reference_instruction(os, instruction)
    }
}

/// Pops a bitfield struct; pushes a bitfield value extracted from it.
#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: *const Type,
    pub bit_field: BitField,
}

#[cfg(feature = "torque_base")]
impl LoadBitFieldInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const LOAD_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::construct_copy(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const LOAD_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::construct_move(&raw mut (*this).bit_field, &raw mut (*p1).bit_field);
    }

    #[inline]
    pub unsafe fn assign_load_bit_field_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::assign(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const LOAD_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        BitField::destroy(&raw mut (*this).bit_field);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for LoadBitFieldInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { LoadBitFieldInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl LoadBitFieldInstruction {
    #[inline]
    pub unsafe fn construct(this: *mut Self, bit_field_struct_type: *const Type, bit_field: *mut BitField) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const LOAD_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = bit_field_struct_type;
        BitField::construct_move(&raw mut (*this).bit_field, bit_field);
    }
}

pub static LOAD_BIT_FIELD_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23LoadBitFieldInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstructionVtable {
    pub clone: unsafe fn(*const LoadBitFieldInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut LoadBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadBitFieldInstruction),
    pub delete: unsafe fn(*mut LoadBitFieldInstruction),
    pub type_instruction: unsafe fn(*const LoadBitFieldInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const LoadBitFieldInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const LoadBitFieldInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const LoadBitFieldInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for LoadBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadBitFieldInstruction) { LoadBitFieldInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static LOAD_BIT_FIELD_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<LoadBitFieldInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOAD_BIT_FIELD_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LoadBitFieldInstructionVtable {
            clone: LoadBitFieldInstruction::clone,
            assign: LoadBitFieldInstruction::assign,
            destroy: LoadBitFieldInstruction::destroy,
            delete: |p0| unsafe {
                LoadBitFieldInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: LoadBitFieldInstruction::type_instruction,
            recompute_definition_locations: LoadBitFieldInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_load_bit_field_instruction(
    os: *mut basic_ostream,
    instruction: *const LoadBitFieldInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(
            rt::ok!(print_type(print_str(os, c"LoadBitField ".as_ptr()), (*instruction).bit_field_struct_type)),
            c", ".as_ptr(),
        ),
        &raw const (*instruction).bit_field.name_and_type.name,
    )
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<LoadBitFieldInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const LoadBitFieldInstruction) -> Self {
        print_load_bit_field_instruction(os, instruction)
    }
}

/// Pops a bitfield value and a bitfield struct; pushes a new bitfield struct
/// containing the updated value.
#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: *const Type,
    pub bit_field: BitField,
    /// Allows skipping the mask step if we know the starting value is zero.
    pub starts_as_zero: bool,
}

#[cfg(feature = "torque_base")]
impl StoreBitFieldInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const STORE_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::construct_copy(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const STORE_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::construct_move(&raw mut (*this).bit_field, &raw mut (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
    }

    #[inline]
    pub unsafe fn assign_store_bit_field_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::assign(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const STORE_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        BitField::destroy(&raw mut (*this).bit_field);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for StoreBitFieldInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { StoreBitFieldInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl StoreBitFieldInstruction {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        bit_field_struct_type: *const Type,
        bit_field: *mut BitField,
        starts_as_zero: bool,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const STORE_BIT_FIELD_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = bit_field_struct_type;
        BitField::construct_move(&raw mut (*this).bit_field, bit_field);
        (*this).starts_as_zero = starts_as_zero;
    }
}

pub static STORE_BIT_FIELD_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24StoreBitFieldInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstructionVtable {
    pub clone: unsafe fn(*const StoreBitFieldInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut StoreBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreBitFieldInstruction),
    pub delete: unsafe fn(*mut StoreBitFieldInstruction),
    pub type_instruction: unsafe fn(*const StoreBitFieldInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const StoreBitFieldInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const StoreBitFieldInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const StoreBitFieldInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for StoreBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreBitFieldInstruction) { StoreBitFieldInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static STORE_BIT_FIELD_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<StoreBitFieldInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STORE_BIT_FIELD_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StoreBitFieldInstructionVtable {
            clone: StoreBitFieldInstruction::clone,
            assign: StoreBitFieldInstruction::assign,
            destroy: StoreBitFieldInstruction::destroy,
            delete: |p0| unsafe {
                StoreBitFieldInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: StoreBitFieldInstruction::type_instruction,
            recompute_definition_locations: StoreBitFieldInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_store_bit_field_instruction(
    os: *mut basic_ostream,
    instruction: *const StoreBitFieldInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(
            rt::ok!(print_type(print_str(os, c"StoreBitField ".as_ptr()), (*instruction).bit_field_struct_type)),
            c", ".as_ptr(),
        ),
        &raw const (*instruction).bit_field.name_and_type.name,
    );
    if (*instruction).starts_as_zero {
        print_str(os, c", starts_as_zero".as_ptr());
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<StoreBitFieldInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const StoreBitFieldInstruction) -> Self {
        print_store_bit_field_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstruction {
    pub base: InstructionBase,
    pub intrinsic: *mut Intrinsic,
    pub specialization_types: VectorTypePtrAllocator,
    pub constexpr_arguments: VectorStringAllocator,
}

#[cfg(feature = "torque_base")]
impl CallIntrinsicInstruction {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            intrinsic: (*p1).intrinsic,
            specialization_types: VectorTypePtrAllocator::new_move(&raw mut (*p1).specialization_types),
            constexpr_arguments: VectorStringAllocator::new_move(&raw mut (*p1).constexpr_arguments),
        };
        this.base.vptr = &raw const CALL_INTRINSIC_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const CALL_INTRINSIC_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).intrinsic = (*p1).intrinsic;
        VectorTypePtrAllocator::construct_copy_2(
            &raw mut (*this).specialization_types,
            &raw const (*p1).specialization_types,
        );

        VectorStringAllocator::construct_copy_3(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
    }

    #[inline]
    pub unsafe fn assign_call_intrinsic_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).intrinsic = (*p1).intrinsic;
        VectorTypePtrAllocator::assign_x_vector(
            &raw mut (*this).specialization_types,
            &raw const (*p1).specialization_types,
        );
        VectorStringAllocator::assign_x_vector_5(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CALL_INTRINSIC_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_8(&raw mut (*this).constexpr_arguments);
        VectorTypePtrAllocator::destroy_3(&raw mut (*this).specialization_types);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallIntrinsicInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallIntrinsicInstruction {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        intrinsic: *mut Intrinsic,
        specialization_types: *mut VectorTypePtrAllocator,
        constexpr_arguments: *mut VectorStringAllocator,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const CALL_INTRINSIC_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).intrinsic = intrinsic;
        (*this).specialization_types = VectorTypePtrAllocator::new_move(specialization_types);

        VectorStringAllocator::construct_copy_3(&raw mut (*this).constexpr_arguments, constexpr_arguments);
    }
}

pub static CALL_INTRINSIC_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24CallIntrinsicInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstructionVtable {
    pub clone: unsafe fn(*const CallIntrinsicInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallIntrinsicInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallIntrinsicInstruction),
    pub delete: unsafe fn(*mut CallIntrinsicInstruction),
    pub type_instruction: unsafe fn(*const CallIntrinsicInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallIntrinsicInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallIntrinsicInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallIntrinsicInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIntrinsicInstruction) { CallIntrinsicInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_INTRINSIC_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallIntrinsicInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_INTRINSIC_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallIntrinsicInstructionVtable {
            clone: CallIntrinsicInstruction::clone,
            assign: CallIntrinsicInstruction::assign,
            destroy: CallIntrinsicInstruction::destroy,
            delete: |p0| unsafe {
                CallIntrinsicInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: CallIntrinsicInstruction::type_instruction,
            recompute_definition_locations: CallIntrinsicInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub constexpr_arguments: VectorStringAllocator,
    pub catch_block: optional<*mut Block>,
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroInstruction {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            macro_: (*p1).macro_,
            constexpr_arguments: VectorStringAllocator::new_move(&raw mut (*p1).constexpr_arguments),
            catch_block: (*p1).catch_block,
        };
        this.base.vptr = &raw const CALL_CSA_MACRO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const CALL_CSA_MACRO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        VectorStringAllocator::construct_copy_3(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).catch_block = (*p1).catch_block;
    }

    #[inline]
    pub unsafe fn assign_call_csa_macro_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        VectorStringAllocator::assign_x_vector_5(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CALL_CSA_MACRO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_8(&raw mut (*this).constexpr_arguments);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallCsaMacroInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroInstruction {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        macro_: *mut Macro,
        constexpr_arguments: *mut VectorStringAllocator,
        catch_block: optional<*mut Block>,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const CALL_CSA_MACRO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = macro_;
        VectorStringAllocator::construct_copy_3(&raw mut (*this).constexpr_arguments, constexpr_arguments);
        (*this).catch_block = catch_block;
    }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        if (*this).catch_block.to_bool() {
            VectorBlockPtrAllocator_2::push_back_4(
                block_list,
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
            );
        }
    }
}

pub static CALL_CSA_MACRO_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23CallCsaMacroInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstructionVtable {
    pub clone: unsafe fn(*const CallCsaMacroInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallCsaMacroInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroInstruction),
    pub type_instruction: unsafe fn(*const CallCsaMacroInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallCsaMacroInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallCsaMacroInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallCsaMacroInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroInstruction) { CallCsaMacroInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_CSA_MACRO_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallCsaMacroInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_CSA_MACRO_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallCsaMacroInstructionVtable {
            clone: CallCsaMacroInstruction::clone,
            assign: CallCsaMacroInstruction::assign,
            destroy: CallCsaMacroInstruction::destroy,
            delete: |p0| unsafe {
                CallCsaMacroInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: CallCsaMacroInstruction::type_instruction,
            recompute_definition_locations: CallCsaMacroInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: CallCsaMacroInstruction::append_successor_blocks,
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub constexpr_arguments: VectorStringAllocator,
    pub return_continuation: optional<*mut Block>,
    pub label_blocks: VectorBlockPtrAllocator_2,
    pub catch_block: optional<*mut Block>,
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroAndBranchInstruction {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            macro_: (*p1).macro_,
            constexpr_arguments: VectorStringAllocator::new_move(&raw mut (*p1).constexpr_arguments),
            return_continuation: (*p1).return_continuation,
            label_blocks: VectorBlockPtrAllocator_2::new_move(&raw mut (*p1).label_blocks),
            catch_block: (*p1).catch_block,
        };
        this.base.vptr = &raw const CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        VectorStringAllocator::construct_copy_3(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );

        (*this).return_continuation = (*p1).return_continuation;
        VectorBlockPtrAllocator_2::construct_copy_2(&raw mut (*this).label_blocks, &raw const (*p1).label_blocks);
        (*this).catch_block = (*p1).catch_block;
    }

    #[inline]
    pub unsafe fn assign_call_csa_macro_and_branch_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        VectorStringAllocator::assign_x_vector_5(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).return_continuation = (*p1).return_continuation;
        VectorBlockPtrAllocator_2::assign_x_vector(&raw mut (*this).label_blocks, &raw const (*p1).label_blocks);
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        VectorBlockPtrAllocator_2::destroy_3(&raw mut (*this).label_blocks);
        VectorStringAllocator::destroy_8(&raw mut (*this).constexpr_arguments);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallCsaMacroAndBranchInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroAndBranchInstruction {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        macro_: *mut Macro,
        constexpr_arguments: *mut VectorStringAllocator,
        return_continuation: optional<*mut Block>,
        label_blocks: *mut VectorBlockPtrAllocator_2,
        catch_block: optional<*mut Block>,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = macro_;
        VectorStringAllocator::construct_copy_3(&raw mut (*this).constexpr_arguments, constexpr_arguments);

        (*this).return_continuation = return_continuation;
        VectorBlockPtrAllocator_2::construct_copy_2(&raw mut (*this).label_blocks, label_blocks);
        (*this).catch_block = catch_block;
    }

    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        if (*this).catch_block.to_bool() {
            VectorBlockPtrAllocator_2::push_back_4(
                block_list,
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
            );
        }
        if (*this).return_continuation.to_bool() {
            VectorBlockPtrAllocator_2::push_back_4(
                block_list,
                *optional::<*mut Block>::deref(&raw const (*this).return_continuation),
            );
        }
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(&raw const (*this).label_blocks).__i,
            VectorBlockPtrAllocator_2::end_const(&raw const (*this).label_blocks).__i,
        ) {
            VectorBlockPtrAllocator_2::push_back_4(block_list, block);
        }
    }
}

pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque32CallCsaMacroAndBranchInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p(),
    ));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstructionVtable {
    pub clone: unsafe fn(*const CallCsaMacroAndBranchInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallCsaMacroAndBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub type_instruction:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallCsaMacroAndBranchInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroAndBranchInstruction) { CallCsaMacroAndBranchInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE: rt::Const<(
    rt::VTable<CallCsaMacroAndBranchInstructionVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CallCsaMacroAndBranchInstructionVtable {
        clone: CallCsaMacroAndBranchInstruction::clone,
        assign: CallCsaMacroAndBranchInstruction::assign,
        destroy: CallCsaMacroAndBranchInstruction::destroy,
        delete: |p0| unsafe {
            CallCsaMacroAndBranchInstruction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: CallCsaMacroAndBranchInstruction::type_instruction,
        recompute_definition_locations: CallCsaMacroAndBranchInstruction::recompute_definition_locations,
        is_block_terminator: CallCsaMacroAndBranchInstruction::is_block_terminator,
        append_successor_blocks: CallCsaMacroAndBranchInstruction::append_successor_blocks,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub result_type: *const Type,
    pub constexpr_arguments: VectorStringAllocator,
}

#[cfg(feature = "torque_base")]
impl MakeLazyNodeInstruction {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            macro_: (*p1).macro_,
            result_type: (*p1).result_type,
            constexpr_arguments: VectorStringAllocator::new_move(&raw mut (*p1).constexpr_arguments),
        };
        this.base.vptr = &raw const MAKE_LAZY_NODE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const MAKE_LAZY_NODE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        (*this).result_type = (*p1).result_type;
        VectorStringAllocator::construct_copy_3(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
    }

    #[inline]
    pub unsafe fn assign_make_lazy_node_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        (*this).result_type = (*p1).result_type;
        VectorStringAllocator::assign_x_vector_5(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MAKE_LAZY_NODE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_8(&raw mut (*this).constexpr_arguments);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl NewMove for MakeLazyNodeInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { MakeLazyNodeInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl MakeLazyNodeInstruction {
    #[inline]
    pub unsafe fn new(
        macro_: *mut Macro,
        result_type: *const Type,
        constexpr_arguments: *mut VectorStringAllocator,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            macro_,
            result_type,
            constexpr_arguments: VectorStringAllocator::new_move(constexpr_arguments),
        };
        this.base.vptr = &raw const MAKE_LAZY_NODE_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static MAKE_LAZY_NODE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23MakeLazyNodeInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstructionVtable {
    pub clone: unsafe fn(*const MakeLazyNodeInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut MakeLazyNodeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut MakeLazyNodeInstruction),
    pub delete: unsafe fn(*mut MakeLazyNodeInstruction),
    pub type_instruction: unsafe fn(*const MakeLazyNodeInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const MakeLazyNodeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const MakeLazyNodeInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const MakeLazyNodeInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for MakeLazyNodeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut MakeLazyNodeInstruction) { MakeLazyNodeInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static MAKE_LAZY_NODE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<MakeLazyNodeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: MAKE_LAZY_NODE_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: MakeLazyNodeInstructionVtable {
            clone: MakeLazyNodeInstruction::clone,
            assign: MakeLazyNodeInstruction::assign,
            destroy: MakeLazyNodeInstruction::destroy,
            delete: |p0| unsafe {
                MakeLazyNodeInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: MakeLazyNodeInstruction::type_instruction,
            recompute_definition_locations: MakeLazyNodeInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub builtin: *mut Builtin,
    pub argc: usize,
    pub catch_block: optional<*mut Block>,
}

#[cfg(feature = "torque_base")]
impl CallBuiltinInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_BUILTIN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.builtin = (*p1).builtin;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_BUILTIN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.builtin = (*p1).builtin;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn assign_call_builtin_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).builtin = (*p1).builtin;
        (*this).argc = (*p1).argc;
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallBuiltinInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallBuiltinInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { (*this).is_tailcall }

    #[inline]
    pub unsafe fn new(
        is_tailcall: bool,
        builtin: *mut Builtin,
        argc: usize,
        catch_block: optional<*mut Block>,
    ) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CALL_BUILTIN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.builtin = builtin;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        if (*this).catch_block.to_bool() {
            VectorBlockPtrAllocator_2::push_back_4(
                block_list,
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
            );
        }
    }
}

pub static CALL_BUILTIN_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22CallBuiltinInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstructionVtable {
    pub clone: unsafe fn(*const CallBuiltinInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallBuiltinInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinInstruction),
    pub delete: unsafe fn(*mut CallBuiltinInstruction),
    pub type_instruction: unsafe fn(*const CallBuiltinInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallBuiltinInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallBuiltinInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallBuiltinInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinInstruction) { CallBuiltinInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_BUILTIN_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallBuiltinInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_BUILTIN_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallBuiltinInstructionVtable {
            clone: CallBuiltinInstruction::clone,
            assign: CallBuiltinInstruction::assign,
            destroy: CallBuiltinInstruction::destroy,
            delete: |p0| unsafe {
                CallBuiltinInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: CallBuiltinInstruction::type_instruction,
            recompute_definition_locations: CallBuiltinInstruction::recompute_definition_locations,
            is_block_terminator: CallBuiltinInstruction::is_block_terminator,
            append_successor_blocks: CallBuiltinInstruction::append_successor_blocks,
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub type_: *const BuiltinPointerType,
    pub argc: usize,
}

#[cfg(feature = "torque_base")]
impl CallBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.type_ = (*p1).type_;
        this.argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.type_ = (*p1).type_;
        this.argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn assign_call_builtin_pointer_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).type_ = (*p1).type_;
        (*this).argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallBuiltinPointerInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { (*this).is_tailcall }

    #[inline]
    pub unsafe fn new(is_tailcall: bool, type_: *const BuiltinPointerType, argc: usize) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.type_ = type_;
        this.argc = argc;
        this
    }
}

pub static CALL_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque29CallBuiltinPointerInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstructionVtable {
    pub clone: unsafe fn(*const CallBuiltinPointerInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub type_instruction:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallBuiltinPointerInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallBuiltinPointerInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinPointerInstruction) { CallBuiltinPointerInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallBuiltinPointerInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallBuiltinPointerInstructionVtable {
            clone: CallBuiltinPointerInstruction::clone,
            assign: CallBuiltinPointerInstruction::assign,
            destroy: CallBuiltinPointerInstruction::destroy,
            delete: |p0| unsafe {
                CallBuiltinPointerInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: CallBuiltinPointerInstruction::type_instruction,
            recompute_definition_locations: CallBuiltinPointerInstruction::recompute_definition_locations,
            is_block_terminator: CallBuiltinPointerInstruction::is_block_terminator,
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_call_builtin_pointer_instruction(
    os: *mut basic_ostream,
    instruction: *const CallBuiltinPointerInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(
        print_str(
            rt::ok!(print_type(print_str(os, c"CallBuiltinPointer ".as_ptr()), (*instruction).type_ as *const Type)),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        print_str(os, c", is_tailcall".as_ptr());
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<CallBuiltinPointerInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const CallBuiltinPointerInstruction) -> Self {
        print_call_builtin_pointer_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub runtime_function: *mut RuntimeFunction,
    pub argc: usize,
    pub catch_block: optional<*mut Block>,
}

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_RUNTIME_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.runtime_function = (*p1).runtime_function;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        this.vptr = &raw const CALL_RUNTIME_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.runtime_function = (*p1).runtime_function;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn assign_call_runtime_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).runtime_function = (*p1).runtime_function;
        (*this).argc = (*p1).argc;
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { CallRuntimeInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    #[inline]
    pub unsafe fn new(
        is_tailcall: bool,
        runtime_function: *mut RuntimeFunction,
        argc: usize,
        catch_block: optional<*mut Block>,
    ) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional<*mut Block>),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CALL_RUNTIME_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.runtime_function = runtime_function;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        if (*this).catch_block.to_bool() {
            VectorBlockPtrAllocator_2::push_back_4(
                block_list,
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
            );
        }
    }
}

pub static CALL_RUNTIME_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22CallRuntimeInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstructionVtable {
    pub clone: unsafe fn(*const CallRuntimeInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut CallRuntimeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallRuntimeInstruction),
    pub delete: unsafe fn(*mut CallRuntimeInstruction),
    pub type_instruction: unsafe fn(*const CallRuntimeInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallRuntimeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallRuntimeInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const CallRuntimeInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeInstruction) { CallRuntimeInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CALL_RUNTIME_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallRuntimeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_RUNTIME_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallRuntimeInstructionVtable {
            clone: CallRuntimeInstruction::clone,
            assign: CallRuntimeInstruction::assign,
            destroy: CallRuntimeInstruction::destroy,
            delete: |p0| unsafe {
                CallRuntimeInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: CallRuntimeInstruction::type_instruction,
            recompute_definition_locations: CallRuntimeInstruction::recompute_definition_locations,
            is_block_terminator: CallRuntimeInstruction::is_block_terminator,
            append_successor_blocks: CallRuntimeInstruction::append_successor_blocks,
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstruction {
    pub base: InstructionBase,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

#[cfg(feature = "torque_base")]
impl BranchInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(p1 as *const InstructionBase),
            if_true: (*p1).if_true,
            if_false: (*p1).if_false,
        };
        this.base.vptr = &raw const BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(&raw const (*p1).base),
            if_true: (*p1).if_true,
            if_false: (*p1).if_false,
        };
        this.base.vptr = &raw const BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_branch_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for BranchInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { BranchInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl BranchInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        VectorBlockPtrAllocator_2::push_back_4(block_list, (*this).if_true);
        VectorBlockPtrAllocator_2::push_back_4(block_list, (*this).if_false);
    }

    #[inline]
    pub unsafe fn new(if_true: *mut Block, if_false: *mut Block) -> Self {
        let mut this = Self { base: InstructionBase::new(), if_true, if_false };
        this.base.vptr = &raw const BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17BranchInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstructionVtable {
    pub clone: unsafe fn(*const BranchInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut BranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut BranchInstruction),
    pub delete: unsafe fn(*mut BranchInstruction),
    pub type_instruction: unsafe fn(*const BranchInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const BranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const BranchInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const BranchInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for BranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchInstruction) { BranchInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static BRANCH_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<BranchInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BRANCH_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BranchInstructionVtable {
            clone: BranchInstruction::clone,
            assign: BranchInstruction::assign,
            destroy: BranchInstruction::destroy,
            delete: |p0| unsafe {
                BranchInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: BranchInstruction::type_instruction,
            recompute_definition_locations: BranchInstruction::recompute_definition_locations,
            is_block_terminator: BranchInstruction::is_block_terminator,
            append_successor_blocks: BranchInstruction::append_successor_blocks,
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstruction {
    pub base: InstructionBase,
    pub condition: basic_string<i8>,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

#[cfg(feature = "torque_base")]
impl ConstexprBranchInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const CONSTEXPR_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const CONSTEXPR_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).condition, &raw mut (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
    }

    #[inline]
    pub unsafe fn assign_constexpr_branch_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CONSTEXPR_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).condition);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for ConstexprBranchInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { ConstexprBranchInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl ConstexprBranchInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        VectorBlockPtrAllocator_2::push_back_4(block_list, (*this).if_true);
        VectorBlockPtrAllocator_2::push_back_4(block_list, (*this).if_false);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        condition: *mut basic_string<i8>,
        if_true: *mut Block,
        if_false: *mut Block,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const CONSTEXPR_BRANCH_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).condition, condition);
        (*this).if_true = if_true;
        (*this).if_false = if_false;
    }
}

pub static CONSTEXPR_BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque26ConstexprBranchInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstructionVtable {
    pub clone: unsafe fn(*const ConstexprBranchInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut ConstexprBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ConstexprBranchInstruction),
    pub delete: unsafe fn(*mut ConstexprBranchInstruction),
    pub type_instruction: unsafe fn(*const ConstexprBranchInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const ConstexprBranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const ConstexprBranchInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const ConstexprBranchInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for ConstexprBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstexprBranchInstruction) { ConstexprBranchInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static CONSTEXPR_BRANCH_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<ConstexprBranchInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CONSTEXPR_BRANCH_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ConstexprBranchInstructionVtable {
            clone: ConstexprBranchInstruction::clone,
            assign: ConstexprBranchInstruction::assign,
            destroy: ConstexprBranchInstruction::destroy,
            delete: |p0| unsafe {
                ConstexprBranchInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: ConstexprBranchInstruction::type_instruction,
            recompute_definition_locations: ConstexprBranchInstruction::recompute_definition_locations,
            is_block_terminator: ConstexprBranchInstruction::is_block_terminator,
            append_successor_blocks: ConstexprBranchInstruction::append_successor_blocks,
        },
    },));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstruction {
    pub base: InstructionBase,
    pub destination: *mut Block,
}

#[cfg(feature = "torque_base")]
impl GotoInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), destination: (*p1).destination };
        this.base.vptr = &raw const GOTO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), destination: (*p1).destination };
        this.base.vptr = &raw const GOTO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_goto_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).destination = (*p1).destination;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for GotoInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { GotoInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl GotoInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(this: *const Self, block_list: *mut VectorBlockPtrAllocator_2) {
        VectorBlockPtrAllocator_2::push_back_4(block_list, (*this).destination);
    }

    #[inline]
    pub unsafe fn new(destination: *mut Block) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination };
        this.base.vptr = &raw const GOTO_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GOTO_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15GotoInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstructionVtable {
    pub clone: unsafe fn(*const GotoInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut GotoInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoInstruction),
    pub delete: unsafe fn(*mut GotoInstruction),
    pub type_instruction: unsafe fn(*const GotoInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const GotoInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const GotoInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const GotoInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for GotoInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoInstruction) { GotoInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static GOTO_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<GotoInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GOTO_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GotoInstructionVtable {
        clone: GotoInstruction::clone,
        assign: GotoInstruction::assign,
        destroy: GotoInstruction::destroy,
        delete: |p0| unsafe {
            GotoInstruction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: GotoInstruction::type_instruction,
        recompute_definition_locations: GotoInstruction::recompute_definition_locations,
        is_block_terminator: GotoInstruction::is_block_terminator,
        append_successor_blocks: GotoInstruction::append_successor_blocks,
    },
},));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstruction {
    pub base: InstructionBase,
    pub destination: basic_string<i8>,
    pub variable_names: VectorStringAllocator,
}

#[cfg(feature = "torque_base")]
impl GotoExternalInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const GOTO_EXTERNAL_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).destination, &raw const (*p1).destination);

        VectorStringAllocator::construct_copy_3(&raw mut (*this).variable_names, &raw const (*p1).variable_names);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const GOTO_EXTERNAL_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).destination, &raw mut (*p1).destination);
        (*this).variable_names = VectorStringAllocator::new_move(&raw mut (*p1).variable_names);
    }

    #[inline]
    pub unsafe fn assign_goto_external_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).destination, &raw const (*p1).destination);
        VectorStringAllocator::assign_x_vector_5(&raw mut (*this).variable_names, &raw const (*p1).variable_names);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const GOTO_EXTERNAL_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_8(&raw mut (*this).variable_names);
        <basic_string<i8>>::destroy(&raw mut (*this).destination);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for GotoExternalInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { GotoExternalInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl GotoExternalInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        destination: *mut basic_string<i8>,
        variable_names: *mut VectorStringAllocator,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const GOTO_EXTERNAL_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).destination, destination);

        (*this).variable_names = VectorStringAllocator::new_move(variable_names);
    }
}

pub static GOTO_EXTERNAL_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23GotoExternalInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstructionVtable {
    pub clone: unsafe fn(*const GotoExternalInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut GotoExternalInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoExternalInstruction),
    pub delete: unsafe fn(*mut GotoExternalInstruction),
    pub type_instruction: unsafe fn(*const GotoExternalInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const GotoExternalInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const GotoExternalInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const GotoExternalInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for GotoExternalInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoExternalInstruction) { GotoExternalInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static GOTO_EXTERNAL_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<GotoExternalInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GOTO_EXTERNAL_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoExternalInstructionVtable {
            clone: GotoExternalInstruction::clone,
            assign: GotoExternalInstruction::assign,
            destroy: GotoExternalInstruction::destroy,
            delete: |p0| unsafe {
                GotoExternalInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: GotoExternalInstruction::type_instruction,
            recompute_definition_locations: GotoExternalInstruction::recompute_definition_locations,
            is_block_terminator: GotoExternalInstruction::is_block_terminator,
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_goto_external_instruction(
    os: *mut basic_ostream,
    instruction: *const GotoExternalInstruction,
) -> *mut basic_ostream {
    print_string(print_str(os, c"GotoExternal ".as_ptr()), &raw const (*instruction).destination);
    for name in rt::each(
        VectorStringAllocator::begin_const(&raw const (*instruction).variable_names).__i,
        VectorStringAllocator::end_const(&raw const (*instruction).variable_names).__i,
    ) {
        print_string(print_str(os, c", ".as_ptr()), name);
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<GotoExternalInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const GotoExternalInstruction) -> Self {
        print_goto_external_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstruction {
    pub base: InstructionBase,
    /// How many values to return.
    pub count: usize,
}

#[cfg(feature = "torque_base")]
impl ReturnInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(p1 as *const InstructionBase), count: (*p1).count };
        this.base.vptr = &raw const RETURN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(&raw const (*p1).base), count: (*p1).count };
        this.base.vptr = &raw const RETURN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_return_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).count = (*p1).count;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for ReturnInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { ReturnInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl ReturnInstruction {
    #[inline]
    pub unsafe fn new(count: usize) -> Self {
        let mut this = Self { base: InstructionBase::new(), count };
        this.base.vptr = &raw const RETURN_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool { true }
}

pub static RETURN_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ReturnInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstructionVtable {
    pub clone: unsafe fn(*const ReturnInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut ReturnInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ReturnInstruction),
    pub delete: unsafe fn(*mut ReturnInstruction),
    pub type_instruction: unsafe fn(*const ReturnInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const ReturnInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const ReturnInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const ReturnInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for ReturnInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnInstruction) { ReturnInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static RETURN_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<ReturnInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RETURN_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ReturnInstructionVtable {
            clone: ReturnInstruction::clone,
            assign: ReturnInstruction::assign,
            destroy: ReturnInstruction::destroy,
            delete: |p0| unsafe {
                ReturnInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: ReturnInstruction::type_instruction,
            recompute_definition_locations: ReturnInstruction::recompute_definition_locations,
            is_block_terminator: ReturnInstruction::is_block_terminator,
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_return_instruction(
    os: *mut basic_ostream,
    instruction: *const ReturnInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(print_str(os, c"Return count: ".as_ptr()), (*instruction).count)
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<ReturnInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const ReturnInstruction) -> Self {
        print_return_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstruction {
    pub base: InstructionBase,
    pub message: basic_string<i8>,
}

#[cfg(feature = "torque_base")]
impl PrintErrorInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).base.vptr = &raw const PRINT_ERROR_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(&raw const (*p1).base);
        (*this).base.vptr = &raw const PRINT_ERROR_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn assign_print_error_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).message, &raw const (*p1).message);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PRINT_ERROR_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).message);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for PrintErrorInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { PrintErrorInstruction::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl PrintErrorInstruction {
    #[inline]
    pub unsafe fn construct(this: *mut Self, message: *mut basic_string<i8>) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).base.vptr = &raw const PRINT_ERROR_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, message);
    }
}

pub static PRINT_ERROR_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque21PrintErrorInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstructionVtable {
    pub clone: unsafe fn(*const PrintErrorInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut PrintErrorInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PrintErrorInstruction),
    pub delete: unsafe fn(*mut PrintErrorInstruction),
    pub type_instruction: unsafe fn(*const PrintErrorInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PrintErrorInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PrintErrorInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PrintErrorInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for PrintErrorInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrintErrorInstruction) { PrintErrorInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static PRINT_ERROR_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PrintErrorInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PRINT_ERROR_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PrintErrorInstructionVtable {
            clone: PrintErrorInstruction::clone,
            assign: PrintErrorInstruction::assign,
            destroy: PrintErrorInstruction::destroy,
            delete: |p0| unsafe {
                PrintErrorInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: PrintErrorInstruction::type_instruction,
            recompute_definition_locations: PrintErrorInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_print_error_instruction(
    os: *mut basic_ostream,
    instruction: *const PrintErrorInstruction,
) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    print_string(print_str(os, c"PrintConstantString ".as_ptr()), {
        string_literal_quote(t.p(), &raw const (*instruction).message);
        t.live()
    })
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<PrintErrorInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const PrintErrorInstruction) -> Self {
        print_print_error_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub kind: AbortInstructionKind,
    pub message: basic_string<i8>,
}

#[cfg(feature = "torque_base")]
impl AbortInstruction {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);

        (*this).vptr = &raw const ABORT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_copy(p1 as *const InstructionBase);
        (*this).vptr = &raw const ABORT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn assign_abort_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).kind = (*p1).kind;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).message, &raw const (*p1).message);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const ABORT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).message);
        InstructionBase::destroy(this as *mut InstructionBase);
    }
}

#[cfg(feature = "torque_base")]
impl ConstructMove for AbortInstruction {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { AbortInstruction::construct_move(this, p1) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbortInstructionKind {
    DebugBreak,
    Unreachable,
    AssertionFailure,
}

#[cfg(feature = "torque_base")]
impl AbortInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(this: *const Self) -> bool {
        !matches!((*this).kind, AbortInstructionKind::DebugBreak)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, kind: AbortInstructionKind, message: *mut basic_string<i8>) {
        *(this as *mut InstructionBase) = InstructionBase::new();

        (*this).vptr = &raw const ABORT_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = kind;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, message);
    }

    #[inline]
    pub unsafe fn kind_to_string(kind: AbortInstructionKind) -> *const i8 {
        match kind {
            AbortInstructionKind::DebugBreak => c"kDebugBreak".as_ptr(),
            AbortInstructionKind::Unreachable => c"kUnreachable".as_ptr(),
            AbortInstructionKind::AssertionFailure => c"kAssertionFailure".as_ptr(),
        }
    }
}

pub static ABORT_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque16AbortInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()));

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstructionVtable {
    pub clone: unsafe fn(*const AbortInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut AbortInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut AbortInstruction),
    pub delete: unsafe fn(*mut AbortInstruction),
    pub type_instruction: unsafe fn(*const AbortInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const AbortInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const AbortInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const AbortInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for AbortInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortInstruction) { AbortInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static ABORT_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<AbortInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ABORT_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AbortInstructionVtable {
        clone: AbortInstruction::clone,
        assign: AbortInstruction::assign,
        destroy: AbortInstruction::destroy,
        delete: |p0| unsafe {
            AbortInstruction::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_instruction: AbortInstruction::type_instruction,
        recompute_definition_locations: AbortInstruction::recompute_definition_locations,
        is_block_terminator: AbortInstruction::is_block_terminator,
        append_successor_blocks: |p0, p1| unsafe {
            InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
        },
    },
},));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_abort_instruction(
    os: *mut basic_ostream,
    instruction: *const AbortInstruction,
) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    print_string(
        print_str(
            print_str(print_str(os, c"Abort ".as_ptr()), AbortInstruction::kind_to_string((*instruction).kind)),
            c", ".as_ptr(),
        ),
        {
            string_literal_quote(t.p(), &raw const (*instruction).message);
            t.live()
        },
    )
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<AbortInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const AbortInstruction) -> Self {
        print_abort_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstruction {
    pub base: InstructionBase,
    pub destination_type: *const Type,
}

#[cfg(feature = "torque_base")]
impl UnsafeCastInstruction {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(p1 as *const InstructionBase),
            destination_type: (*p1).destination_type,
        };
        this.base.vptr = &raw const UNSAFE_CAST_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(&raw const (*p1).base), destination_type: (*p1).destination_type };
        this.base.vptr = &raw const UNSAFE_CAST_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_unsafe_cast_instruction(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).destination_type = (*p1).destination_type;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionBase::destroy(this as *mut InstructionBase); }
}

#[cfg(feature = "torque_base")]
impl NewMove for UnsafeCastInstruction {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { UnsafeCastInstruction::new_move(p1) }
}

#[cfg(feature = "torque_base")]
impl UnsafeCastInstruction {
    #[inline]
    pub unsafe fn new(destination_type: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination_type };
        this.base.vptr = &raw const UNSAFE_CAST_INSTRUCTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static UNSAFE_CAST_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque21UnsafeCastInstructionE", INSTRUCTION_BASE_TYPE_INFO.p()),
);

#[cfg(feature = "torque_base")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstructionVtable {
    pub clone: unsafe fn(*const UnsafeCastInstruction) -> UniquePtrInstructionBase,
    pub assign: unsafe fn(*mut UnsafeCastInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut UnsafeCastInstruction),
    pub delete: unsafe fn(*mut UnsafeCastInstruction),
    pub type_instruction: unsafe fn(*const UnsafeCastInstruction, *mut Stack<*const Type>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const UnsafeCastInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const UnsafeCastInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const UnsafeCastInstruction, *mut VectorBlockPtrAllocator_2),
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for UnsafeCastInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeCastInstruction) { UnsafeCastInstruction::destroy(this) }
}

#[cfg(feature = "torque_base")]
pub static UNSAFE_CAST_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<UnsafeCastInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: UNSAFE_CAST_INSTRUCTION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: UnsafeCastInstructionVtable {
            clone: UnsafeCastInstruction::clone,
            assign: UnsafeCastInstruction::assign,
            destroy: UnsafeCastInstruction::destroy,
            delete: |p0| unsafe {
                UnsafeCastInstruction::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_instruction: UnsafeCastInstruction::type_instruction,
            recompute_definition_locations: UnsafeCastInstruction::recompute_definition_locations,
            is_block_terminator: |p0| unsafe { InstructionBase::is_block_terminator(p0 as *const InstructionBase) },
            append_successor_blocks: |p0, p1| unsafe {
                InstructionBase::append_successor_blocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn print_unsafe_cast_instruction(
    os: *mut basic_ostream,
    instruction: *const UnsafeCastInstruction,
) -> *mut basic_ostream {
    rt::ok!(print_type(print_str(os, c"UnsafeCast ".as_ptr()), (*instruction).destination_type))
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<UnsafeCastInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const UnsafeCastInstruction) -> Self {
        print_unsafe_cast_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl AbortInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_abort_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub trait KKind_2: Sized {
    unsafe fn value() -> &'static rt::Const<InstructionKind>;
}

pub static ABORT_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::AbortInstruction);

#[cfg(feature = "torque_base")]
impl BranchInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_branch_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub trait KKind: Sized {
    unsafe fn value() -> &'static rt::Const<InstructionKind>;
}

pub static BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::BranchInstruction);

#[cfg(feature = "torque_base")]
impl CallBuiltinInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_builtin_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static CALL_BUILTIN_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallBuiltinInstruction);

#[cfg(feature = "torque_base")]
impl CallBuiltinPointerInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_builtin_pointer_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static CALL_BUILTIN_POINTER_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallBuiltinPointerInstruction);

#[cfg(feature = "torque_base")]
impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_csa_macro_and_branch_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallCsaMacroAndBranchInstruction);

#[cfg(feature = "torque_base")]
impl CallCsaMacroInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_csa_macro_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static CALL_CSA_MACRO_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallCsaMacroInstruction);

#[cfg(feature = "torque_base")]
impl CallIntrinsicInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_intrinsic_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static CALL_INTRINSIC_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallIntrinsicInstruction);

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_call_runtime_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static CALL_RUNTIME_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallRuntimeInstruction);

#[cfg(feature = "torque_base")]
impl ConstexprBranchInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_constexpr_branch_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static CONSTEXPR_BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::ConstexprBranchInstruction);

#[cfg(feature = "torque_base")]
impl DeleteRangeInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_delete_range_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static DELETE_RANGE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::DeleteRangeInstruction);

#[cfg(feature = "torque_base")]
impl GotoExternalInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_goto_external_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static GOTO_EXTERNAL_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::GotoExternalInstruction);

#[cfg(feature = "torque_base")]
impl GotoInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_goto_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static GOTO_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::GotoInstruction);

#[cfg(feature = "torque_base")]
impl LoadBitFieldInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_load_bit_field_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static LOAD_BIT_FIELD_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::LoadBitFieldInstruction);

#[cfg(feature = "torque_base")]
impl LoadReferenceInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_load_reference_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static LOAD_REFERENCE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::LoadReferenceInstruction);

#[cfg(feature = "torque_base")]
impl MakeLazyNodeInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_make_lazy_node_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static MAKE_LAZY_NODE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::MakeLazyNodeInstruction);

#[cfg(feature = "torque_base")]
impl NamespaceConstantInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_namespace_constant_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static NAMESPACE_CONSTANT_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::NamespaceConstantInstruction);

#[cfg(feature = "torque_base")]
impl PeekInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_peek_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static PEEK_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::PeekInstruction);

#[cfg(feature = "torque_base")]
impl PokeInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_poke_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static POKE_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::PokeInstruction);

#[cfg(feature = "torque_base")]
impl PrintErrorInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_print_error_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static PRINT_ERROR_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PrintErrorInstruction);

#[cfg(feature = "torque_base")]
impl PushBuiltinPointerInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_push_builtin_pointer_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static PUSH_BUILTIN_POINTER_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PushBuiltinPointerInstruction);

#[cfg(feature = "torque_base")]
impl PushUninitializedInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_push_uninitialized_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static PUSH_UNINITIALIZED_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PushUninitializedInstruction);

#[cfg(feature = "torque_base")]
impl ReturnInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_return_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static RETURN_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::ReturnInstruction);

#[cfg(feature = "torque_base")]
impl StoreBitFieldInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_store_bit_field_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p({
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;

            Self::construct_copy(p, this);
            p
        } as *mut InstructionBase)
    }
}

pub static STORE_BIT_FIELD_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::StoreBitFieldInstruction);

#[cfg(feature = "torque_base")]
impl StoreReferenceInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_store_reference_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static STORE_REFERENCE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::StoreReferenceInstruction);

#[cfg(feature = "torque_base")]
impl UnsafeCastInstruction {
    pub unsafe fn assign(this: *mut Self, other: *const InstructionBase) {
        Self::assign_unsafe_cast_instruction(this, other as *const Self);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrInstructionBase {
        UniquePtrInstructionBase::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        ) as *mut InstructionBase)
    }
}

pub static UNSAFE_CAST_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::UnsafeCastInstruction);

#[cfg(feature = "torque_base")]
impl KKind_2 for AbortInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &ABORT_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for BranchInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &BRANCH_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_BUILTIN_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_BUILTIN_POINTER_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_CSA_MACRO_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_INTRINSIC_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CALL_RUNTIME_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for ConstexprBranchInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &CONSTEXPR_BRANCH_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for DeleteRangeInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &DELETE_RANGE_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for GotoExternalInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &GOTO_EXTERNAL_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for GotoInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &GOTO_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for LoadBitFieldInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &LOAD_BIT_FIELD_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for LoadReferenceInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &LOAD_REFERENCE_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for MakeLazyNodeInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &MAKE_LAZY_NODE_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &NAMESPACE_CONSTANT_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for PeekInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &PEEK_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for PokeInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &POKE_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for PrintErrorInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &PRINT_ERROR_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for PushBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &PUSH_BUILTIN_POINTER_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for PushUninitializedInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &PUSH_UNINITIALIZED_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for ReturnInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &RETURN_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind_2 for StoreBitFieldInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &STORE_BIT_FIELD_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for StoreReferenceInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &STORE_REFERENCE_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
impl KKind for UnsafeCastInstruction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<InstructionKind> { &UNSAFE_CAST_INSTRUCTION_KIND }
}

#[cfg(feature = "torque_base")]
pub unsafe fn expect_type(expected: *const Type, actual: *const Type) {
    if expected != actual {
        {
            report_error_type::<15, *const Type, 12>(
                rt::literal(b"expected type \0"),
                expected,
                rt::literal(b" but found \0"),
                actual,
            );
            return rt::nothing();
        };
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn expect_subtype(subtype: *const Type, supertype: *const Type) {
    if !((**(subtype as *const *const TypeVtable)).is_subtype_of)(subtype, supertype) {
        {
            report_error_type::<6, *const Type, 22>(
                rt::literal(b"type \0"),
                subtype,
                rt::literal(b" is not a subtype of \0"),
                supertype,
            );
            return rt::nothing();
        };
    }
}

#[cfg(feature = "torque_base")]
impl PeekInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let mut type_ = *Stack::<*const Type>::peek(stack, (*this).slot);
        if (*this).widened_type.to_bool() {
            if TypeBase::is_top_type(type_ as *const TypeBase) {
                let top_type: *const TopType = TopType::cast(type_ as *const TypeBase);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            add_str(t_2.p(), c"use of ".as_ptr(), {
                                TopType::reason(t.p(), top_type);
                                t.live()
                            });
                            t_2.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(expect_subtype(type_, *optional::<*const Type>::deref(&raw const (*this).widened_type)));
            type_ = *optional::<*const Type>::deref(&raw const (*this).widened_type);
        }
        Stack::<*const Type>::push(stack, type_);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::push(locations, *Stack::<DefinitionLocation>::peek(locations, (*this).slot));
    }
}

#[cfg(feature = "torque_base")]
impl PokeInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let mut type_ = *Stack::<*const Type>::top(stack);
        if (*this).widened_type.to_bool() {
            rt::ok!(expect_subtype(type_, *optional::<*const Type>::deref(&raw const (*this).widened_type)));
            type_ = *optional::<*const Type>::deref(&raw const (*this).widened_type);
        }
        Stack::<*const Type>::poke(stack, (*this).slot, type_);
        Stack::<*const Type>::pop(stack);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::poke(locations, (*this).slot, Stack::<DefinitionLocation>::pop(locations));
    }
}

#[cfg(feature = "torque_base")]
impl DeleteRangeInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        Stack::<*const Type>::delete_range(stack, (*this).range);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::delete_range(locations, (*this).range);
    }
}

#[cfg(feature = "torque_base")]
impl PushUninitializedInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        Stack::<*const Type>::push(stack, (*this).type_);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl PushBuiltinPointerInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        Stack::<*const Type>::push(stack, (*this).type_);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl NamespaceConstantInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        {
            rt::temp!(t, VectorTypePtrAllocator);
            Stack::<*const Type>::push_many(stack, {
                rt::ok!(lower_type(t.p(), Value::type_((*this).constant as *const Value)));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        let mut i: usize = 0;
        while i < rt::ok!(Self::get_value_definition_count(this)) {
            Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_type(t.p(), Value::type_((*this).constant as *const Value)));
            t.live()
        })
    }
}

pub trait GetValueDefinition: Sized {
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation;
}

#[cfg(feature = "torque_base")]
impl NamespaceConstantInstruction {
    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        NamespaceConstantInstruction::get_value_definition(this, index)
    }
}

pub trait PrintNamespaceConstantInstruction<T>: Sized {
    unsafe fn print_namespace_constant_instruction(os: *mut basic_ostream, instruction: *const T)
    -> *mut basic_ostream;
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_namespace_constant_instruction(
    os: *mut basic_ostream,
    instruction: *const NamespaceConstantInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(os, c"NamespaceConstant ".as_ptr()),
        NamespaceConstant::external_name((*instruction).constant),
    )
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<NamespaceConstantInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const NamespaceConstantInstruction) -> Self {
        print_namespace_constant_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl InstructionBase {
    pub unsafe fn invalidate_transient_types(this: *const Self, stack: *mut Stack<*const Type>) {
        let mut current: *mut *const Type = Stack::<*const Type>::begin(stack);
        while current != Stack::<*const Type>::end(stack) {
            if ((**(*current as *const *const TypeVtable)).is_transient)(*current) {
                rt::local!(stream, basic_stringstream);
                basic_stringstream::construct(stream);
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(
                        print_str(
                            rt::ok!(print_type(
                                print_str(
                                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"type ".as_ptr()
                                ),
                                *current
                            )),
                            c" is made invalid by transitioning callable invocation at ".as_ptr(),
                        ),
                        {
                            position_as_string(t.p(), (*this).pos);
                            t.live()
                        },
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    *current = TypeOracle::get_top_type(
                        {
                            basic_stringstream::str(t.p(), stream);
                            t.live()
                        },
                        *current,
                    ) as *const Type;
                }
            }
            current = current.add(1);
        }
    }
}

#[cfg(feature = "torque_base")]
impl CallIntrinsicInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).intrinsic as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = VectorTypePtrAllocator::size(parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: *const Type = Stack::<*const Type>::pop(stack);
            let parameter_type = *VectorTypePtrAllocator::back(parameter_types);
            VectorTypePtrAllocator::pop_back(parameter_types);
            if arg_type != parameter_type {
                {
                    report_error_i8::<11, *mut isize, 17, Type, 17, *const Type, *const Type>(
                        rt::literal(b"parameter \0"),
                        &raw mut i,
                        rt::literal(b": expected type \0"),
                        parameter_type,
                        rt::literal(b" but found type \0"),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if Callable::is_transitioning((*this).intrinsic as *const Callable) {
            rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            Stack::<*const Type>::push_many(stack, {
                rt::ok!(lower_type(t.p(), (*Callable::signature((*this).intrinsic as *const Callable)).return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).intrinsic as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, VectorTypePtrAllocator::size(parameter_types));
            t.live();
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::get_value_definition_count(this)) {
            Stack::<DefinitionLocation>::push(
                locations,
                DefinitionLocation::instruction(this as *const InstructionBase, i),
            );
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_type(t.p(), (*Callable::signature((*this).intrinsic as *const Callable)).return_type));
            t.live()
        })
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        CallIntrinsicInstruction::get_value_definition(this, index)
    }
}

pub trait PrintMakeLazyNodeInstruction<T>: Sized {
    unsafe fn print_make_lazy_node_instruction(os: *mut basic_ostream, instruction: *const T) -> *mut basic_ostream;
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_call_intrinsic_instruction(
    os: *mut basic_ostream,
    instruction: *const CallIntrinsicInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(os, c"CallIntrinsic ".as_ptr()),
        Callable::readable_name((*instruction).intrinsic as *const Callable),
    );
    if !VectorTypePtrAllocator::empty(&raw const (*instruction).specialization_types) {
        print_str(os, c"<".as_ptr());
        rt::ok!(print_comma_separated_list_list_type::<*mut PrintCallIntrinsicInstructionClosure>(
            os,
            &raw const (*instruction).specialization_types,
            &mut PrintCallIntrinsicInstructionClosure { _empty: 0 }
        ));
        print_str(os, c">".as_ptr());
    }
    print_str(os, c"(".as_ptr());
    print_comma_separated_list_string(os, &raw const (*instruction).constexpr_arguments);
    print_str(os, c")".as_ptr());
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<CallIntrinsicInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const CallIntrinsicInstruction) -> Self {
        print_call_intrinsic_instruction(os, instruction)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintCallIntrinsicInstructionClosure {
    pub _empty: u8,
}

impl PrintCallIntrinsicInstructionClosure {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(this: *const Self, type_: *const Type) -> *const Type { type_ }
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = VectorTypePtrAllocator::size(parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: *const Type = Stack::<*const Type>::pop(stack);
            let parameter_type = *VectorTypePtrAllocator::back(parameter_types);
            VectorTypePtrAllocator::pop_back(parameter_types);
            if arg_type != parameter_type {
                {
                    report_error_i8::<11, *mut isize, 17, Type, 17, *const Type, *const Type>(
                        rt::literal(b"parameter \0"),
                        &raw mut i,
                        rt::literal(b": expected type \0"),
                        parameter_type,
                        rt::literal(b" but found type \0"),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if Callable::is_transitioning((*this).macro_ as *const Callable) {
            rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            rt::local!(catch_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(catch_stack, stack);
            let _catch_stack = rt::guard(catch_stack);
            Stack::<*const Type>::push(catch_stack, rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!(Block::set_input_types(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                catch_stack
            ));
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            Stack::<*const Type>::push_many(stack, {
                rt::ok!(lower_type(t.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, VectorTypePtrAllocator::size(parameter_types));
            t.live();
        }
        if (*this).catch_block.to_bool() {
            Stack::<DefinitionLocation>::push(
                locations,
                *optional::<DefinitionLocation>::deref_mut_4(&mut rt::ok!(Self::get_exception_object_definition(this))),
            );
            Block::merge_input_definitions(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack::<DefinitionLocation>::pop(locations);
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::get_value_definition_count(this)) {
            Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
            i += 1;
        }
    }

    pub unsafe fn get_exception_object_definition(this: *const Self) -> optional<DefinitionLocation> {
        if !(*this).catch_block.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut DefinitionLocation::instruction(
            this as *const InstructionBase,
            rt::ok!(Self::get_value_definition_count(this)),
        ))
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_type(t.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
            t.live()
        })
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        CallCsaMacroInstruction::get_value_definition(this, index)
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_call_csa_macro_instruction(
    os: *mut basic_ostream,
    instruction: *const CallCsaMacroInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(os, c"CallCsaMacro ".as_ptr()),
        Callable::readable_name((*instruction).macro_ as *const Callable),
    );
    print_str(os, c"(".as_ptr());
    print_comma_separated_list_string(os, &raw const (*instruction).constexpr_arguments);
    print_str(os, c")".as_ptr());
    if (*instruction).catch_block.to_bool() {
        basic_ostream::shl_usize(
            print_str(os, c", catch block ".as_ptr()),
            Block::id(*optional::<*mut Block>::deref(&raw const (*instruction).catch_block)),
        );
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<CallCsaMacroInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const CallCsaMacroInstruction) -> Self {
        print_call_csa_macro_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = VectorTypePtrAllocator::size(parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: *const Type = Stack::<*const Type>::pop(stack);
            let parameter_type = *VectorTypePtrAllocator::back(parameter_types);
            VectorTypePtrAllocator::pop_back(parameter_types);
            if arg_type != parameter_type {
                {
                    report_error_i8::<11, *mut isize, 17, Type, 17, *const Type, *const Type>(
                        rt::literal(b"parameter \0"),
                        &raw mut i,
                        rt::literal(b": expected type \0"),
                        parameter_type,
                        rt::literal(b" but found type \0"),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if VectorBlockPtrAllocator_2::size(&raw const (*this).label_blocks)
            != VectorLabelDeclaration::size(&raw const (*Callable::signature((*this).macro_ as *const Callable)).labels)
        {
            {
                report_error::<*const [i8; 23], *const [i8; 23]>(rt::literal(b"wrong number of labels\0"));
                return rt::nothing();
            };
        }
        let mut i: usize = 0;
        while i < VectorBlockPtrAllocator_2::size(&raw const (*this).label_blocks) {
            {
                rt::local!(continuation_stack, Stack<*const Type>);
                Stack::<*const Type>::construct_copy(continuation_stack, stack);
                let _continuation_stack = rt::guard(continuation_stack);
                {
                    rt::temp!(t, VectorTypePtrAllocator);
                    Stack::<*const Type>::push_many(continuation_stack, {
                        rt::ok!(lower_parameter_types(
                            t.p(),
                            &raw const (*VectorLabelDeclaration::index_const(
                                &raw const (*Callable::signature((*this).macro_ as *const Callable)).labels,
                                i
                            ))
                            .types
                        ));
                        t.live()
                    });
                }
                rt::ok!(Block::set_input_types(
                    *VectorBlockPtrAllocator_2::index_const(&raw const (*this).label_blocks, i),
                    continuation_stack
                ));
            }
            i += 1;
        }
        if Callable::is_transitioning((*this).macro_ as *const Callable) {
            rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            rt::local!(catch_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(catch_stack, stack);
            let _catch_stack = rt::guard(catch_stack);
            Stack::<*const Type>::push(catch_stack, rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!(Block::set_input_types(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                catch_stack
            ));
        }
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type
            != rt::ok!(TypeOracle::get_never_type())
        {
            rt::local!(return_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(return_stack, stack);
            let _return_stack = rt::guard(return_stack);
            {
                rt::temp!(t, VectorTypePtrAllocator);
                Stack::<*const Type>::push_many(return_stack, {
                    rt::ok!(lower_type(t.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                    t.live()
                });
            }
            if eq_x_2::<*mut Block>((*this).return_continuation, NULLOPT) {
                {
                    report_error::<*const [i8; 29], *const [i8; 29]>(rt::literal(b"missing return continuation.\0"));
                    return rt::nothing();
                };
            }
            rt::ok!(Block::set_input_types(
                *optional::<*mut Block>::deref(&raw const (*this).return_continuation),
                return_stack
            ));
        } else if !eq_x_2::<*mut Block>((*this).return_continuation, NULLOPT) {
            {
                report_error::<*const [i8; 33], *const [i8; 33]>(rt::literal(b"unreachable return continuation.\0"));
                return rt::nothing();
            };
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, VectorTypePtrAllocator::size(parameter_types));
            t.live();
        }
        let mut label_index: usize = 0;
        while label_index < VectorBlockPtrAllocator_2::size(&raw const (*this).label_blocks) {
            let count: usize = rt::ok!(Self::get_label_value_definition_count(this, label_index));
            for i in 0..count {
                Stack::<DefinitionLocation>::push(
                    locations,
                    rt::ok!(Self::get_label_value_definition(this, label_index, i)),
                );
            }
            Block::merge_input_definitions(
                *VectorBlockPtrAllocator_2::index_const(&raw const (*this).label_blocks, label_index),
                locations,
                worklist,
            );
            {
                rt::temp!(t, VectorDefinitionLocation);
                Stack::<DefinitionLocation>::pop_many(t.p(), locations, count);
                t.live();
            }
            label_index += 1;
        }
        if (*this).catch_block.to_bool() {
            Stack::<DefinitionLocation>::push(
                locations,
                *optional::<DefinitionLocation>::deref_mut_4(&mut rt::ok!(Self::get_exception_object_definition(this))),
            );
            Block::merge_input_definitions(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack::<DefinitionLocation>::pop(locations);
        }
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type
            != rt::ok!(TypeOracle::get_never_type())
        {
            if (*this).return_continuation.to_bool() {
                let count: usize = rt::ok!(Self::get_value_definition_count(this));
                for i in 0..count {
                    Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
                }
                Block::merge_input_definitions(
                    *optional::<*mut Block>::deref(&raw const (*this).return_continuation),
                    locations,
                    worklist,
                );
                {
                    rt::temp!(t, VectorDefinitionLocation);
                    Stack::<DefinitionLocation>::pop_many(t.p(), locations, count);
                    t.live();
                }
            }
        }
    }

    pub unsafe fn get_label_count(this: *const Self) -> usize {
        VectorBlockPtrAllocator_2::size(&raw const (*this).label_blocks)
    }

    pub unsafe fn get_label_value_definition_count(this: *const Self, label: usize) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_parameter_types(
                t.p(),
                &raw const (*VectorLabelDeclaration::index_const(
                    &raw const (*Callable::signature((*this).macro_ as *const Callable)).labels,
                    label
                ))
                .types
            ));
            t.live()
        })
    }

    pub unsafe fn get_label_value_definition(this: *const Self, label: usize, index: usize) -> DefinitionLocation {
        let mut offset: usize =
            rt::ok!(Self::get_value_definition_count(this)).wrapping_add(if (*this).catch_block.to_bool() {
                1i32
            } else {
                0i32
            } as usize);
        for label_index in 0..label {
            offset = offset.wrapping_add(rt::ok!(Self::get_label_value_definition_count(this, label_index)));
        }
        DefinitionLocation::instruction(this as *const InstructionBase, offset.wrapping_add(index))
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type
            == rt::ok!(TypeOracle::get_never_type())
        {
            return 0;
        }
        if !(*this).return_continuation.to_bool() {
            return 0;
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            VectorTypePtrAllocator::size({
                rt::ok!(lower_type(t.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                t.live()
            })
        }
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        CallCsaMacroAndBranchInstruction::get_value_definition(this, index)
    }
}

#[cfg(feature = "torque_base")]
impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn get_exception_object_definition(this: *const Self) -> optional<DefinitionLocation> {
        if !(*this).catch_block.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut DefinitionLocation::instruction(
            this as *const InstructionBase,
            rt::ok!(Self::get_value_definition_count(this)),
        ))
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_call_csa_macro_and_branch_instruction(
    os: *mut basic_ostream,
    instruction: *const CallCsaMacroAndBranchInstruction,
) -> *mut basic_ostream {
    print_string(
        print_str(os, c"CallCsaMacroAndBranch ".as_ptr()),
        Callable::readable_name((*instruction).macro_ as *const Callable),
    );
    print_str(os, c"(".as_ptr());
    print_comma_separated_list_string(os, &raw const (*instruction).constexpr_arguments);
    print_str(os, c")".as_ptr());
    if (*instruction).return_continuation.to_bool() {
        basic_ostream::shl_usize(
            print_str(os, c", return continuation ".as_ptr()),
            Block::id(*optional::<*mut Block>::deref(&raw const (*instruction).return_continuation)),
        );
    }
    if !VectorBlockPtrAllocator_2::empty(&raw const (*instruction).label_blocks) {
        print_str(os, c", label blocks ".as_ptr());
        print_comma_separated_list_list::<*mut Block, PrintCallCsaMacroAndBranchInstructionClosure>(
            os,
            &raw const (*instruction).label_blocks,
            &mut PrintCallCsaMacroAndBranchInstructionClosure { _empty: 0 },
        );
    }
    if (*instruction).catch_block.to_bool() {
        basic_ostream::shl_usize(
            print_str(os, c", catch block ".as_ptr()),
            Block::id(*optional::<*mut Block>::deref(&raw const (*instruction).catch_block)),
        );
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<CallCsaMacroAndBranchInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(
        os: Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
    ) -> Self {
        print_call_csa_macro_and_branch_instruction(os, instruction)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintCallCsaMacroAndBranchInstructionClosure {
    pub _empty: u8,
}

impl PrintCallCsaMacroAndBranchInstructionClosure {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(this: *const Self, block: *mut Block) -> usize { Block::id(block) }
}

#[cfg(feature = "torque_base")]
impl CallBuiltinInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(VectorTypePtrAllocator);
        Stack::<*const Type>::pop_many(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        if {
            rt::temp!(t, VectorTypePtrAllocator);
            !eq(&raw const argument_types, {
                rt::ok!(lower_parameter_types_parameter_types(
                    t.p(),
                    &raw const (*Callable::signature((*this).builtin as *const Callable)).parameter_types,
                    0
                ));
                t.live()
            })
        } {
            {
                report_error::<*const [i8; 21], *const [i8; 21]>(rt::literal(b"wrong argument types\0"));
                return rt::nothing();
            };
        }
        if Callable::is_transitioning((*this).builtin as *const Callable) {
            rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            rt::local!(catch_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(catch_stack, stack);
            let _catch_stack = rt::guard(catch_stack);
            Stack::<*const Type>::push(catch_stack, rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!(Block::set_input_types(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                catch_stack
            ));
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            Stack::<*const Type>::push_many(stack, {
                rt::ok!(lower_type(t.p(), (*Callable::signature((*this).builtin as *const Callable)).return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, (*this).argc);
            t.live();
        }
        if (*this).catch_block.to_bool() {
            Stack::<DefinitionLocation>::push(
                locations,
                *optional::<DefinitionLocation>::deref_mut_4(&mut rt::ok!(Self::get_exception_object_definition(this))),
            );
            Block::merge_input_definitions(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack::<DefinitionLocation>::pop(locations);
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::get_value_definition_count(this)) {
            Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_type(t.p(), (*Callable::signature((*this).builtin as *const Callable)).return_type));
            t.live()
        })
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        CallBuiltinInstruction::get_value_definition(this, index)
    }
}

#[cfg(feature = "torque_base")]
impl CallBuiltinInstruction {
    pub unsafe fn get_exception_object_definition(this: *const Self) -> optional<DefinitionLocation> {
        if !(*this).catch_block.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut DefinitionLocation::instruction(
            this as *const InstructionBase,
            rt::ok!(Self::get_value_definition_count(this)),
        ))
    }
}

#[cfg(feature = "torque_base")]
impl CallBuiltinPointerInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(VectorTypePtrAllocator);
        Stack::<*const Type>::pop_many(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        let f: *const BuiltinPointerType =
            BuiltinPointerType::dynamic_cast(Stack::<*const Type>::pop(stack) as *const TypeBase);
        if f.is_null() {
            {
                report_error::<*const [i8; 31], *const [i8; 31]>(rt::literal(b"expected function pointer type\0"));
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, VectorTypePtrAllocator);
            !eq(&raw const argument_types, {
                rt::ok!(lower_parameter_types(t.p(), BuiltinPointerType::parameter_types(f)));
                t.live()
            })
        } {
            {
                report_error::<*const [i8; 21], *const [i8; 21]>(rt::literal(b"wrong argument types\0"));
                return rt::nothing();
            };
        }
        // TODO(turbofan): Only invalidate transient types if the function pointer
        // type is transitioning.
        rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        {
            rt::temp!(t, VectorTypePtrAllocator);
            Stack::<*const Type>::push_many(stack, {
                rt::ok!(lower_type(t.p(), BuiltinPointerType::return_type(f)));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, (*this).argc.wrapping_add(1));
            t.live();
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::get_value_definition_count(this)) {
            Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        rt::temp!(t, VectorTypePtrAllocator);
        VectorTypePtrAllocator::size({
            rt::ok!(lower_type(t.p(), BuiltinPointerType::return_type((*this).type_)));
            t.live()
        })
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_call_builtin_instruction(
    os: *mut basic_ostream,
    instruction: *const CallBuiltinInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(
        print_str(
            print_string(
                print_str(os, c"CallBuiltin ".as_ptr()),
                Callable::readable_name((*instruction).builtin as *const Callable),
            ),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        print_str(os, c", is_tailcall".as_ptr());
    }
    if (*instruction).catch_block.to_bool() {
        basic_ostream::shl_usize(
            print_str(os, c", catch block ".as_ptr()),
            Block::id(*optional::<*mut Block>::deref(&raw const (*instruction).catch_block)),
        );
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<CallBuiltinInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const CallBuiltinInstruction) -> Self {
        print_call_builtin_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(VectorTypePtrAllocator);
        Stack::<*const Type>::pop_many(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        if {
            rt::temp!(t, VectorTypePtrAllocator);
            !eq(&raw const argument_types, {
                rt::ok!(lower_parameter_types_parameter_types(
                    t.p(),
                    &raw const (*Callable::signature((*this).runtime_function as *const Callable)).parameter_types,
                    (*this).argc
                ));
                t.live()
            })
        } {
            {
                report_error::<*const [i8; 21], *const [i8; 21]>(rt::literal(b"wrong argument types\0"));
                return rt::nothing();
            };
        }
        if Callable::is_transitioning((*this).runtime_function as *const Callable) {
            rt::ok!(InstructionBase::invalidate_transient_types(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            rt::local!(catch_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(catch_stack, stack);
            let _catch_stack = rt::guard(catch_stack);
            Stack::<*const Type>::push(catch_stack, rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!(Block::set_input_types(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                catch_stack
            ));
        }
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            {
                rt::temp!(t, VectorTypePtrAllocator);
                Stack::<*const Type>::push_many(stack, {
                    rt::ok!(lower_type(t.p(), return_type));
                    t.live()
                });
            }
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, (*this).argc);
            t.live();
        }
        if (*this).catch_block.to_bool() {
            Stack::<DefinitionLocation>::push(
                locations,
                *optional::<DefinitionLocation>::deref_mut_4(&mut rt::ok!(Self::get_exception_object_definition(this))),
            );
            Block::merge_input_definitions(
                *optional::<*mut Block>::deref(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack::<DefinitionLocation>::pop(locations);
        }
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            let mut i: usize = 0;
            while i < rt::ok!(Self::get_value_definition_count(this)) {
                Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this, i));
                i += 1;
            }
        }
    }

    pub unsafe fn get_value_definition_count(this: *const Self) -> usize {
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type == rt::ok!(TypeOracle::get_never_type()) {
            return 0;
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            VectorTypePtrAllocator::size({
                rt::ok!(lower_type(t.p(), return_type));
                t.live()
            })
        }
    }

    pub unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, index)
    }
}

#[cfg(feature = "torque_base")]
impl GetValueDefinition for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation {
        CallRuntimeInstruction::get_value_definition(this, index)
    }
}

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    pub unsafe fn get_exception_object_definition(this: *const Self) -> optional<DefinitionLocation> {
        if !(*this).catch_block.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut DefinitionLocation::instruction(
            this as *const InstructionBase,
            rt::ok!(Self::get_value_definition_count(this)),
        ))
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_call_runtime_instruction(
    os: *mut basic_ostream,
    instruction: *const CallRuntimeInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(
        print_str(
            print_string(
                print_str(os, c"CallRuntime ".as_ptr()),
                Callable::readable_name((*instruction).runtime_function as *const Callable),
            ),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        print_str(os, c", is_tailcall".as_ptr());
    }
    if (*instruction).catch_block.to_bool() {
        basic_ostream::shl_usize(
            print_str(os, c", catch block ".as_ptr()),
            Block::id(*optional::<*mut Block>::deref(&raw const (*instruction).catch_block)),
        );
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<CallRuntimeInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const CallRuntimeInstruction) -> Self {
        print_call_runtime_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl BranchInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        let condition_type: *const Type = Stack::<*const Type>::pop(stack);
        if condition_type != rt::ok!(TypeOracle::get_bool_type()) {
            {
                report_error::<*const [i8; 32], *const [i8; 32]>(rt::literal(b"condition has to have type bool\0"));
                return rt::nothing();
            };
        }
        rt::ok!(Block::set_input_types((*this).if_true, stack));
        rt::ok!(Block::set_input_types((*this).if_false, stack));
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::pop(locations);
        Block::merge_input_definitions((*this).if_true, locations, worklist);
        Block::merge_input_definitions((*this).if_false, locations, worklist);
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_branch_instruction(
    os: *mut basic_ostream,
    instruction: *const BranchInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(
        print_str(
            basic_ostream::shl_usize(print_str(os, c"Branch true: ".as_ptr()), Block::id((*instruction).if_true)),
            c", false: ".as_ptr(),
        ),
        Block::id((*instruction).if_false),
    )
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<BranchInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const BranchInstruction) -> Self {
        print_branch_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl ConstexprBranchInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(Block::set_input_types((*this).if_true, stack));
        rt::ok!(Block::set_input_types((*this).if_false, stack));
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Block::merge_input_definitions((*this).if_true, locations, worklist);
        Block::merge_input_definitions((*this).if_false, locations, worklist);
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_constexpr_branch_instruction(
    os: *mut basic_ostream,
    instruction: *const ConstexprBranchInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    print_string(print_str(os, c"ConstexprBranch ".as_ptr()), &raw const (*instruction).condition),
                    c", true: ".as_ptr(),
                ),
                Block::id((*instruction).if_true),
            ),
            c", false: ".as_ptr(),
        ),
        Block::id((*instruction).if_false),
    )
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<ConstexprBranchInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const ConstexprBranchInstruction) -> Self {
        print_constexpr_branch_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl GotoInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(Block::set_input_types((*this).destination, stack));
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Block::merge_input_definitions((*this).destination, locations, worklist);
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_goto_instruction(
    os: *mut basic_ostream,
    instruction: *const GotoInstruction,
) -> *mut basic_ostream {
    basic_ostream::shl_usize(print_str(os, c"Goto ".as_ptr()), Block::id((*instruction).destination))
}

#[cfg(feature = "torque_base")]
impl PrintNamespaceConstantInstruction<GotoInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_namespace_constant_instruction(os: Self, instruction: *const GotoInstruction) -> Self {
        print_goto_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl GotoExternalInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        if VectorStringAllocator::size(&raw const (*this).variable_names) != Stack::<*const Type>::size(stack) {
            {
                report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                    b"goto external label with wrong parameter count.\0",
                ));
                return rt::nothing();
            };
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
    }
}

#[cfg(feature = "torque_base")]
impl ReturnInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        {
            rt::temp!(t, VectorTypePtrAllocator);
            rt::ok!(ControlFlowGraph::set_return_type(cfg, {
                Stack::<*const Type>::pop_many(t.p(), stack, (*this).count);
                t.live()
            }));
        }
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, (*this).count);
            t.live();
        }
    }
}

#[cfg(feature = "torque_base")]
impl PrintErrorInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {}

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
    }
}

#[cfg(feature = "torque_base")]
impl AbortInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {}

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
    }
}

#[cfg(feature = "torque_base")]
impl UnsafeCastInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        Stack::<*const Type>::poke(stack, Stack::<*const Type>::above_top(stack).sub(1), (*this).destination_type);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::poke(
            locations,
            Stack::<DefinitionLocation>::above_top(locations).sub(1),
            Self::get_value_definition(this),
        );
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl LoadReferenceInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(expect_type(rt::ok!(TypeOracle::get_int_ptr_type()), Stack::<*const Type>::pop(stack)));
        rt::ok!(expect_subtype(
            Stack::<*const Type>::pop(stack),
            rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(TypeOracle::get_heap_object_type()),
                rt::ok!(TypeOracle::get_tagged_zero_pattern_type())
            ))
        ));
        Stack::<*const Type>::push(stack, (*this).type_);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl StoreReferenceInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(expect_subtype(Stack::<*const Type>::pop(stack), (*this).type_));
        rt::ok!(expect_type(rt::ok!(TypeOracle::get_int_ptr_type()), Stack::<*const Type>::pop(stack)));
        rt::ok!(expect_subtype(
            Stack::<*const Type>::pop(stack),
            rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(TypeOracle::get_heap_object_type()),
                rt::ok!(TypeOracle::get_tagged_zero_pattern_type())
            ))
        ));
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::pop(locations);
    }
}

#[cfg(feature = "torque_base")]
impl LoadBitFieldInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(expect_type((*this).bit_field_struct_type, Stack::<*const Type>::pop(stack)));
        Stack::<*const Type>::push(stack, (*this).bit_field.name_and_type.type_);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl StoreBitFieldInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::ok!(expect_subtype((*this).bit_field.name_and_type.type_, Stack::<*const Type>::pop(stack)));
        rt::ok!(expect_type((*this).bit_field_struct_type, Stack::<*const Type>::pop(stack)));
        Stack::<*const Type>::push(stack, (*this).bit_field_struct_type);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::pop(locations);
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
impl MakeLazyNodeInstruction {
    pub unsafe fn type_instruction(this: *const Self, stack: *mut Stack<*const Type>, cfg: *mut ControlFlowGraph) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = VectorTypePtrAllocator::size(parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: *const Type = Stack::<*const Type>::pop(stack);
            let parameter_type = *VectorTypePtrAllocator::back(parameter_types);
            VectorTypePtrAllocator::pop_back(parameter_types);
            if arg_type != parameter_type {
                {
                    report_error_i8::<11, *mut isize, 17, Type, 17, *const Type, *const Type>(
                        rt::literal(b"parameter \0"),
                        &raw mut i,
                        rt::literal(b": expected type \0"),
                        parameter_type,
                        rt::literal(b" but found type \0"),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        Stack::<*const Type>::push(stack, (*this).result_type);
    }

    pub unsafe fn recompute_definition_locations(
        this: *const Self,
        locations: *mut Stack<DefinitionLocation>,
        worklist: *mut Worklist,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, VectorDefinitionLocation);
            Stack::<DefinitionLocation>::pop_many(t.p(), locations, VectorTypePtrAllocator::size(parameter_types));
            t.live();
        }
        Stack::<DefinitionLocation>::push(locations, Self::get_value_definition(this));
    }

    pub unsafe fn get_value_definition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::instruction(this as *const InstructionBase, 0)
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn print_make_lazy_node_instruction(
    os: *mut basic_ostream,
    instruction: *const MakeLazyNodeInstruction,
) -> *mut basic_ostream {
    rt::ok!(print_type(
        print_str(
            print_string(
                print_str(os, c"MakeLazyNode ".as_ptr()),
                Callable::readable_name((*instruction).macro_ as *const Callable)
            ),
            c", ".as_ptr()
        ),
        (*instruction).result_type
    ));
    for arg in rt::each(
        VectorStringAllocator::begin_const(&raw const (*instruction).constexpr_arguments).__i,
        VectorStringAllocator::end_const(&raw const (*instruction).constexpr_arguments).__i,
    ) {
        print_string(print_str(os, c", ".as_ptr()), arg);
    }
    os
}

#[cfg(feature = "torque_base")]
impl PrintMakeLazyNodeInstruction<MakeLazyNodeInstruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_make_lazy_node_instruction(os: Self, instruction: *const MakeLazyNodeInstruction) -> Self {
        print_make_lazy_node_instruction(os, instruction)
    }
}

#[cfg(feature = "torque_base")]
impl CallRuntimeInstruction {
    pub unsafe fn is_block_terminator(this: *const Self) -> bool {
        (*this).is_tailcall
            || (*Callable::signature((*this).runtime_function as *const Callable)).return_type
                == rt::ok!(TypeOracle::get_never_type())
    }
}
