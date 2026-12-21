// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instructions.cc, src/torque/instructions.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, eq_value, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str_copy, string};
use crate::lib::vector::{TypeVector, vector};
use crate::src::base::contextual::ContextualVariable;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::FieldSynchronization;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::declarable::{Builtin, Intrinsic, Macro, NamespaceConstant, RuntimeFunction};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition, position_as_string};
use crate::src::torque::torque_code_generator::{OpShl, OpShlMakeLazyNodeInstruction};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    BitField, BuiltinPointerType, TopType, Type, lower_parameter_types, lower_parameter_types_parameter_types,
    lower_type, print_type,
};
use crate::src::torque::utils::{
    BottomOffset, Stack, StackRange, Worklist, print_bottom_offset, print_comma_separated_list_string,
    print_comma_separated_list_with_transform, print_comma_separated_list_with_transform_type_vector,
    print_stack_range, report_error_2, report_error_type, report_error_with_arg, string_literal_quote,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::torque::types::TypeBase};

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
    pub location: Ptr<rt::c_void>,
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
    pub unsafe fn new() -> Self { Self { kind: DefinitionLocationKind::Invalid, location: Ptr::null(), index: 0 } }

    #[inline]
    pub unsafe fn parameter(index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Parameter, Ptr::null(), index)
    }

    #[inline]
    pub unsafe fn phi(block: Ptr<Block>, index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Phi, block.cast(), index)
    }

    #[inline]
    pub unsafe fn instruction(instruction: Ptr<InstructionBase>, index: usize) -> Self {
        Self::with_kind(DefinitionLocationKind::Instruction, instruction.cast(), index)
    }

    #[inline]
    pub unsafe fn is_parameter(&self) -> bool { matches!(self.kind, DefinitionLocationKind::Parameter) }

    #[inline]
    pub unsafe fn is_phi(&self) -> bool { matches!(self.kind, DefinitionLocationKind::Phi) }

    #[inline]
    // DCHECK(is_phi());
    pub unsafe fn get_phi_block(&self) -> Ptr<Block> { self.location.cast() }

    #[inline]
    pub unsafe fn is_phi_from_block(&self, block: Ptr<Block>) -> bool { self.is_phi() && self.get_phi_block() == block }

    #[inline]
    // DCHECK(is_phi());
    pub unsafe fn get_phi_index(&self) -> usize { self.index }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.kind != other.kind {
            return false;
        }
        if self.location != other.location {
            return false;
        }
        self.index == other.index
    }

    #[inline]
    pub unsafe fn lt(&self, other: Ptr<Self>) -> bool {
        if self.kind != other.kind {
            return (self.kind as i32) < other.kind as i32;
        }
        if self.location != other.location {
            return self.location < other.location;
        }
        self.index < other.index
    }

    #[inline]
    pub unsafe fn with_kind(kind: DefinitionLocationKind, location: Ptr<rt::c_void>, index: usize) -> Self {
        Self { kind, location, index }
    }
}

rt::forward!(DefinitionLocation as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBase {
    pub vptr: Ptr<rt::Table>,
    pub pos: SourcePosition,
}

impl InstructionBase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INSTRUCTION_BASE_VTABLE)), pos: other.pos }
    }

    #[inline]
    pub unsafe fn assign_2(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pos = other.pos;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(INSTRUCTION_BASE_VTABLE)),
            pos: *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        }
    }

    #[inline(always)]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<InstructionBaseVtable>>()).clone)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn assign(&self, other: Ptr<Self>) {
        ((*self.p().cast::<Ptr<InstructionBaseVtable>>()).assign)(self.p().raw(), other.raw())
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InstructionBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(((*self.p().cast::<Ptr<InstructionBaseVtable>>()).type_instruction)(
            self.p().raw(),
            stack.raw(),
            cfg.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<InstructionBaseVtable>>()).recompute_definition_locations)(
            self.p().raw(),
            locations.raw(),
            worklist.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn dyn_is_block_terminator(&self) -> bool {
        rt::ok!(((*self.p().cast::<Ptr<InstructionBaseVtable>>()).is_block_terminator)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        ((*self.p().cast::<Ptr<InstructionBaseVtable>>()).append_successor_blocks)(self.p().raw(), block_list.raw())
    }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {}
}

pub static INSTRUCTION_BASE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque15InstructionBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBaseVtable {
    pub clone: unsafe fn(*const InstructionBase) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut InstructionBase, *const InstructionBase),
    pub destroy: unsafe fn(*mut InstructionBase),
    pub delete: unsafe fn(*mut InstructionBase),
    pub type_instruction: unsafe fn(*const InstructionBase, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const InstructionBase, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const InstructionBase) -> bool,
    pub append_successor_blocks: unsafe fn(*const InstructionBase, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for InstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionBase) { InstructionBase::destroy(&*this) }
}

pub static INSTRUCTION_BASE_VTABLE: rt::Const<(rt::VTable<InstructionBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: InstructionBaseVtable {
        clone: |p0| rt::pure_virtual(),
        assign: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| rt::pure_virtual(),
        recompute_definition_locations: |p0, p1, p2| rt::pure_virtual(),
        is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub kind: InstructionKind,
    pub instruction: unique_ptr<InstructionBase, default_delete<InstructionBase>>,
}

impl Instruction {
    #[inline]
    pub unsafe fn destroy(&self) { self.instruction.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new<T: Copy>(instr: Ptr<T>) -> Self
    where
        T: Kind + NewMove,
    {
        Self {
            kind: *<T as Kind>::value().p(),
            instruction: unique_ptr::with_ptr(
                rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), <T as NewMove>::new_move(instr)).cast(),
            ),
        }
    }

    #[inline]
    // DCHECK(Is<T>());
    pub unsafe fn cast<T: Copy>(&self) -> Ptr<T> { self.instruction.deref().cast() }

    #[inline]
    pub unsafe fn is(&self) -> bool { self.kind == *GOTO_INSTRUCTION_KIND.p() }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { kind: other.kind, instruction: (*other.instruction.arrow()).clone() }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.kind == other.kind {
            self.instruction.arrow().assign(other.instruction.deref());
        } else {
            self.m().kind = other.kind;
            self.instruction
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped((*other.instruction.arrow()).clone()).0));
        }
        self.p()
    }

    #[inline]
    pub unsafe fn kind(&self) -> InstructionKind { self.kind }

    #[inline]
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(self.instruction.arrow().type_instruction(stack, cfg));
    }

    #[inline]
    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::ok!(self.instruction.arrow().recompute_definition_locations(locations, worklist));
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<InstructionBase> { self.instruction.get() }
}

impl rt::Destroy for Instruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut Instruction) { Instruction::destroy(&*this) }
}

rt::leads!(Instruction => InstructionBase, |this| this.arrow());

pub trait Kind: Sized {
    unsafe fn value() -> &'static rt::Const<InstructionKind>;
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

rt::forward!(Instruction as NewWithZone<Ptr<Instruction>, false, (), (), (), false>: new(other: Ptr<Instruction>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional_2<Ptr<Type>>,
}

rt::derives!(PeekInstruction, base: InstructionBase);

impl PeekInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            slot: other.slot,
            widened_type: other.widened_type,
        };
        this.vptr = Ptr::new(rt::table!(PEEK_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.cast()), slot: other.slot, widened_type: other.widened_type };
        this.vptr = Ptr::new(rt::table!(PEEK_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_peek_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().slot = other.slot;
        self.m().widened_type = other.widened_type;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(PeekInstruction as NewMove: new_move(other: Ptr<PeekInstruction>) -> Self = Self::new_move);

impl PeekInstruction {
    #[inline]
    pub unsafe fn new(slot: BottomOffset, widened_type: optional_2<Ptr<Type>>) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.vptr = Ptr::new(rt::table!(PEEK_INSTRUCTION_VTABLE));
        this
    }
}

pub static PEEK_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15PeekInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstructionVtable {
    pub clone: unsafe fn(*const PeekInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut PeekInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PeekInstruction),
    pub delete: unsafe fn(*mut PeekInstruction),
    pub type_instruction: unsafe fn(*const PeekInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PeekInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PeekInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PeekInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for PeekInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PeekInstruction) { PeekInstruction::destroy(&*this) }
}

pub static PEEK_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PeekInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PEEK_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: PeekInstructionVtable {
        clone: |p0| unsafe { (*p0).clone() },
        assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
        recompute_definition_locations: |p0, p1, p2| unsafe {
            (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
        },
        is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe {
            Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
        },
    },
},));

#[inline]
pub unsafe fn print_peek_instruction(os: Ptr<ostream>, instruction: Ptr<PeekInstruction>) -> Ptr<ostream> {
    print_bottom_offset(print_str(os, c"Peek ".p()), instruction.slot);
    if instruction.widened_type.to_bool() {
        rt::ok!(print_type(print_str(os, c", ".p()), *instruction.widened_type.deref()));
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<PeekInstruction>: op_shl(os: Self, instruction: Ptr<PeekInstruction>) -> Self = print_peek_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional_2<Ptr<Type>>,
}

rt::derives!(PokeInstruction, base: InstructionBase);

impl PokeInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            slot: other.slot,
            widened_type: other.widened_type,
        };
        this.vptr = Ptr::new(rt::table!(POKE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.cast()), slot: other.slot, widened_type: other.widened_type };
        this.vptr = Ptr::new(rt::table!(POKE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_poke_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().slot = other.slot;
        self.m().widened_type = other.widened_type;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(PokeInstruction as NewMove: new_move(other: Ptr<PokeInstruction>) -> Self = Self::new_move);

impl PokeInstruction {
    #[inline]
    pub unsafe fn new(slot: BottomOffset, widened_type: optional_2<Ptr<Type>>) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.vptr = Ptr::new(rt::table!(POKE_INSTRUCTION_VTABLE));
        this
    }
}

pub static POKE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15PokeInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstructionVtable {
    pub clone: unsafe fn(*const PokeInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut PokeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PokeInstruction),
    pub delete: unsafe fn(*mut PokeInstruction),
    pub type_instruction: unsafe fn(*const PokeInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PokeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PokeInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const PokeInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for PokeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PokeInstruction) { PokeInstruction::destroy(&*this) }
}

pub static POKE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PokeInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: POKE_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: PokeInstructionVtable {
        clone: |p0| unsafe { (*p0).clone() },
        assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
        recompute_definition_locations: |p0, p1, p2| unsafe {
            (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
        },
        is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe {
            Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
        },
    },
},));

#[inline]
pub unsafe fn print_poke_instruction(os: Ptr<ostream>, instruction: Ptr<PokeInstruction>) -> Ptr<ostream> {
    print_bottom_offset(print_str(os, c"Poke ".p()), instruction.slot);
    if instruction.widened_type.to_bool() {
        rt::ok!(print_type(print_str(os, c", ".p()), *instruction.widened_type.deref()));
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<PokeInstruction>: op_shl(os: Self, instruction: Ptr<PokeInstruction>) -> Self = print_poke_instruction);

/// Preserve the top {preserved_slots} number of slots, and delete
/// {deleted_slots} number or slots below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstruction {
    pub base: InstructionBase,
    pub range: StackRange,
}

rt::derives!(DeleteRangeInstruction, base: InstructionBase);

impl DeleteRangeInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), range: other.range };
        this.vptr = Ptr::new(rt::table!(DELETE_RANGE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), range: other.range };
        this.vptr = Ptr::new(rt::table!(DELETE_RANGE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_delete_range_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().range = other.range;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(DeleteRangeInstruction as NewMove: new_move(other: Ptr<DeleteRangeInstruction>) -> Self = Self::new_move);

impl DeleteRangeInstruction {
    #[inline]
    pub unsafe fn new(range: StackRange) -> Self {
        let mut this = Self { base: InstructionBase::new(), range };
        this.vptr = Ptr::new(rt::table!(DELETE_RANGE_INSTRUCTION_VTABLE));
        this
    }
}

pub static DELETE_RANGE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22DeleteRangeInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstructionVtable {
    pub clone: unsafe fn(*const DeleteRangeInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut DeleteRangeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut DeleteRangeInstruction),
    pub delete: unsafe fn(*mut DeleteRangeInstruction),
    pub type_instruction: unsafe fn(*const DeleteRangeInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const DeleteRangeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const DeleteRangeInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const DeleteRangeInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for DeleteRangeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeleteRangeInstruction) { DeleteRangeInstruction::destroy(&*this) }
}

pub static DELETE_RANGE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<DeleteRangeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DELETE_RANGE_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: DeleteRangeInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_delete_range_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<DeleteRangeInstruction>,
) -> Ptr<ostream> {
    print_stack_range(print_str(os, c"DeleteRange ".p()), instruction.range)
}

rt::forward!(Ptr<ostream> as OpShl<DeleteRangeInstruction>: op_shl(os: Self, instruction: Ptr<DeleteRangeInstruction>) -> Self = print_delete_range_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstruction {
    pub base: InstructionBase,
    pub type_: Ptr<Type>,
}

rt::derives!(PushUninitializedInstruction, base: InstructionBase);

impl PushUninitializedInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), type_: other.type_ };
        this.vptr = Ptr::new(rt::table!(PUSH_UNINITIALIZED_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), type_: other.type_ };
        this.vptr = Ptr::new(rt::table!(PUSH_UNINITIALIZED_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_push_uninitialized_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(PushUninitializedInstruction as NewMove: new_move(other: Ptr<PushUninitializedInstruction>) -> Self = Self::new_move);

impl PushUninitializedInstruction {
    #[inline]
    pub unsafe fn new(type_: Ptr<Type>) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.vptr = Ptr::new(rt::table!(PUSH_UNINITIALIZED_INSTRUCTION_VTABLE));
        this
    }
}

pub static PUSH_UNINITIALIZED_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque28PushUninitializedInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstructionVtable {
    pub clone:
        unsafe fn(*const PushUninitializedInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut PushUninitializedInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushUninitializedInstruction),
    pub delete: unsafe fn(*mut PushUninitializedInstruction),
    pub type_instruction: unsafe fn(*const PushUninitializedInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PushUninitializedInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PushUninitializedInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const PushUninitializedInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for PushUninitializedInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushUninitializedInstruction) { PushUninitializedInstruction::destroy(&*this) }
}

pub static PUSH_UNINITIALIZED_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PushUninitializedInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PUSH_UNINITIALIZED_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PushUninitializedInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_push_uninitialized_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<PushUninitializedInstruction>,
) -> Ptr<ostream> {
    rt::ok!(print_type(print_str(os, c"PushUninitialized ".p()), instruction.type_))
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<PushUninitializedInstruction>: op_shl(os: Self, instruction: Ptr<PushUninitializedInstruction>) -> Self = print_push_uninitialized_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstruction {
    pub base: InstructionBase,
    pub external_name: string,
    pub type_: Ptr<Type>,
}

rt::derives!(PushBuiltinPointerInstruction, base: InstructionBase);

impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            external_name: string::new_move(other.external_name.p()),
            type_: other.type_,
        };
        this.vptr = Ptr::new(rt::table!(PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            external_name: string::new_copy(other.external_name.p()),
            type_: other.type_,
        };
        this.vptr = Ptr::new(rt::table!(PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_push_builtin_pointer_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.external_name.assign_str_str_2(other.external_name.p());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        self.external_name.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(PushBuiltinPointerInstruction as NewMove: new_move(other: Ptr<PushBuiltinPointerInstruction>) -> Self = Self::new_move);

impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn construct(&self, external_name: Ptr<string>, type_: Ptr<Type>) {
        *self.p().cast::<InstructionBase>().m() = InstructionBase::new();

        self.m().vptr = Ptr::new(rt::table!(PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        self.m().external_name = string::new_move(external_name);
        self.m().type_ = type_;
        rt::dcheck!(TypeBase::is_builtin_pointer_type(&*type_));
    }
}

pub static PUSH_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque29PushBuiltinPointerInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstructionVtable {
    pub clone:
        unsafe fn(*const PushBuiltinPointerInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut PushBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub type_instruction: unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PushBuiltinPointerInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for PushBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushBuiltinPointerInstruction) { PushBuiltinPointerInstruction::destroy(&*this) }
}

pub static PUSH_BUILTIN_POINTER_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PushBuiltinPointerInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PUSH_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PushBuiltinPointerInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_push_builtin_pointer_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<PushBuiltinPointerInstruction>,
) -> Ptr<ostream> {
    rt::temp!(t, string);
    rt::ok!(print_type(
        print_str(
            print_string(print_str(os, c"PushBuiltinPointer ".p()), {
                string_literal_quote(t.p(), instruction.external_name.p());
                t.live()
            }),
            c", ".p()
        ),
        instruction.type_
    ))
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<PushBuiltinPointerInstruction>: op_shl(os: Self, instruction: Ptr<PushBuiltinPointerInstruction>) -> Self = print_push_builtin_pointer_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstruction {
    pub base: InstructionBase,
    pub constant: Ptr<NamespaceConstant>,
}

rt::derives!(NamespaceConstantInstruction, base: InstructionBase);

impl NamespaceConstantInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), constant: other.constant };
        this.vptr = Ptr::new(rt::table!(NAMESPACE_CONSTANT_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), constant: other.constant };
        this.vptr = Ptr::new(rt::table!(NAMESPACE_CONSTANT_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_namespace_constant_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().constant = other.constant;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(NamespaceConstantInstruction as NewMove: new_move(other: Ptr<NamespaceConstantInstruction>) -> Self = Self::new_move);

impl NamespaceConstantInstruction {
    #[inline]
    pub unsafe fn new(constant: Ptr<NamespaceConstant>) -> Self {
        let mut this = Self { base: InstructionBase::new(), constant };
        this.vptr = Ptr::new(rt::table!(NAMESPACE_CONSTANT_INSTRUCTION_VTABLE));
        this
    }
}

pub static NAMESPACE_CONSTANT_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque28NamespaceConstantInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstructionVtable {
    pub clone:
        unsafe fn(*const NamespaceConstantInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut NamespaceConstantInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut NamespaceConstantInstruction),
    pub delete: unsafe fn(*mut NamespaceConstantInstruction),
    pub type_instruction: unsafe fn(*const NamespaceConstantInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const NamespaceConstantInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const NamespaceConstantInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const NamespaceConstantInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceConstantInstruction) { NamespaceConstantInstruction::destroy(&*this) }
}

pub static NAMESPACE_CONSTANT_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<NamespaceConstantInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NAMESPACE_CONSTANT_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: NamespaceConstantInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstruction {
    pub base: InstructionBase,
    pub type_: Ptr<Type>,
    pub synchronization: FieldSynchronization,
}

rt::derives!(LoadReferenceInstruction, base: InstructionBase);

impl LoadReferenceInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            type_: other.type_,
            synchronization: other.synchronization,
        };
        this.vptr = Ptr::new(rt::table!(LOAD_REFERENCE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            type_: other.type_,
            synchronization: other.synchronization,
        };
        this.vptr = Ptr::new(rt::table!(LOAD_REFERENCE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_load_reference_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().type_ = other.type_;
        self.m().synchronization = other.synchronization;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(LoadReferenceInstruction as NewMove: new_move(other: Ptr<LoadReferenceInstruction>) -> Self = Self::new_move);

impl LoadReferenceInstruction {
    #[inline]
    pub unsafe fn new(type_: Ptr<Type>, synchronization: FieldSynchronization) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_, synchronization };
        this.vptr = Ptr::new(rt::table!(LOAD_REFERENCE_INSTRUCTION_VTABLE));
        this
    }
}

pub static LOAD_REFERENCE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24LoadReferenceInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstructionVtable {
    pub clone:
        unsafe fn(*const LoadReferenceInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut LoadReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadReferenceInstruction),
    pub delete: unsafe fn(*mut LoadReferenceInstruction),
    pub type_instruction: unsafe fn(*const LoadReferenceInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const LoadReferenceInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const LoadReferenceInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const LoadReferenceInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for LoadReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadReferenceInstruction) { LoadReferenceInstruction::destroy(&*this) }
}

pub static LOAD_REFERENCE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<LoadReferenceInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOAD_REFERENCE_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: LoadReferenceInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_load_reference_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<LoadReferenceInstruction>,
) -> Ptr<ostream> {
    rt::ok!(print_type(print_str(os, c"LoadReference ".p()), instruction.type_))
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<LoadReferenceInstruction>: op_shl(os: Self, instruction: Ptr<LoadReferenceInstruction>) -> Self = print_load_reference_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstruction {
    pub base: InstructionBase,
    pub type_: Ptr<Type>,
}

rt::derives!(StoreReferenceInstruction, base: InstructionBase);

impl StoreReferenceInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), type_: other.type_ };
        this.vptr = Ptr::new(rt::table!(STORE_REFERENCE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), type_: other.type_ };
        this.vptr = Ptr::new(rt::table!(STORE_REFERENCE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_store_reference_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(StoreReferenceInstruction as NewMove: new_move(other: Ptr<StoreReferenceInstruction>) -> Self = Self::new_move);

impl StoreReferenceInstruction {
    #[inline]
    pub unsafe fn new(type_: Ptr<Type>) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.vptr = Ptr::new(rt::table!(STORE_REFERENCE_INSTRUCTION_VTABLE));
        this
    }
}

pub static STORE_REFERENCE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25StoreReferenceInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstructionVtable {
    pub clone:
        unsafe fn(*const StoreReferenceInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut StoreReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreReferenceInstruction),
    pub delete: unsafe fn(*mut StoreReferenceInstruction),
    pub type_instruction: unsafe fn(*const StoreReferenceInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const StoreReferenceInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const StoreReferenceInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const StoreReferenceInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for StoreReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreReferenceInstruction) { StoreReferenceInstruction::destroy(&*this) }
}

pub static STORE_REFERENCE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<StoreReferenceInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STORE_REFERENCE_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: StoreReferenceInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_store_reference_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<StoreReferenceInstruction>,
) -> Ptr<ostream> {
    rt::ok!(print_type(print_str(os, c"StoreReference ".p()), instruction.type_))
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<StoreReferenceInstruction>: op_shl(os: Self, instruction: Ptr<StoreReferenceInstruction>) -> Self = print_store_reference_instruction);

/// Pops a bitfield struct; pushes a bitfield value extracted from it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: Ptr<Type>,
    pub bit_field: BitField,
}

rt::derives!(LoadBitFieldInstruction, base: InstructionBase);

impl LoadBitFieldInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            bit_field_struct_type: other.bit_field_struct_type,
            bit_field: BitField::new_move(other.bit_field.p()),
        };
        this.vptr = Ptr::new(rt::table!(LOAD_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            bit_field_struct_type: other.bit_field_struct_type,
            bit_field: BitField::new_copy(other.bit_field.p()),
        };
        this.vptr = Ptr::new(rt::table!(LOAD_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_load_bit_field_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().bit_field_struct_type = other.bit_field_struct_type;
        self.bit_field.assign(other.bit_field.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOAD_BIT_FIELD_INSTRUCTION_VTABLE));
        self.bit_field.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(LoadBitFieldInstruction as NewMove: new_move(other: Ptr<LoadBitFieldInstruction>) -> Self = Self::new_move);

impl LoadBitFieldInstruction {
    #[inline]
    pub unsafe fn new(bit_field_struct_type: Ptr<Type>, bit_field: Ptr<BitField>) -> Self {
        let mut this =
            Self { base: InstructionBase::new(), bit_field_struct_type, bit_field: BitField::new_move(bit_field) };
        this.vptr = Ptr::new(rt::table!(LOAD_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }
}

pub static LOAD_BIT_FIELD_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23LoadBitFieldInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstructionVtable {
    pub clone:
        unsafe fn(*const LoadBitFieldInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut LoadBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadBitFieldInstruction),
    pub delete: unsafe fn(*mut LoadBitFieldInstruction),
    pub type_instruction: unsafe fn(*const LoadBitFieldInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const LoadBitFieldInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const LoadBitFieldInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const LoadBitFieldInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for LoadBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadBitFieldInstruction) { LoadBitFieldInstruction::destroy(&*this) }
}

pub static LOAD_BIT_FIELD_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<LoadBitFieldInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOAD_BIT_FIELD_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: LoadBitFieldInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_load_bit_field_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<LoadBitFieldInstruction>,
) -> Ptr<ostream> {
    print_string(
        print_str(
            rt::ok!(print_type(print_str(os, c"LoadBitField ".p()), instruction.bit_field_struct_type)),
            c", ".p(),
        ),
        instruction.bit_field.name_and_type.name.p(),
    )
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<LoadBitFieldInstruction>: op_shl(os: Self, instruction: Ptr<LoadBitFieldInstruction>) -> Self = print_load_bit_field_instruction);

/// Pops a bitfield value and a bitfield struct; pushes a new bitfield struct
/// containing the updated value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: Ptr<Type>,
    pub bit_field: BitField,
    /// Allows skipping the mask step if we know the starting value is zero.
    pub starts_as_zero: bool,
}

rt::derives!(StoreBitFieldInstruction, base: InstructionBase);

impl StoreBitFieldInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            bit_field_struct_type: other.bit_field_struct_type,
            bit_field: BitField::new_move(other.bit_field.p()),
            starts_as_zero: other.starts_as_zero,
        };
        this.vptr = Ptr::new(rt::table!(STORE_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            bit_field_struct_type: other.bit_field_struct_type,
            bit_field: BitField::new_copy(other.bit_field.p()),
            starts_as_zero: other.starts_as_zero,
        };
        this.vptr = Ptr::new(rt::table!(STORE_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_store_bit_field_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().bit_field_struct_type = other.bit_field_struct_type;
        self.bit_field.assign(other.bit_field.p());
        self.m().starts_as_zero = other.starts_as_zero;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STORE_BIT_FIELD_INSTRUCTION_VTABLE));
        self.bit_field.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(StoreBitFieldInstruction as NewMove: new_move(other: Ptr<StoreBitFieldInstruction>) -> Self = Self::new_move);

impl StoreBitFieldInstruction {
    #[inline]
    pub unsafe fn new(bit_field_struct_type: Ptr<Type>, bit_field: Ptr<BitField>, starts_as_zero: bool) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            bit_field_struct_type,
            bit_field: BitField::new_move(bit_field),
            starts_as_zero,
        };
        this.vptr = Ptr::new(rt::table!(STORE_BIT_FIELD_INSTRUCTION_VTABLE));
        this
    }
}

pub static STORE_BIT_FIELD_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24StoreBitFieldInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstructionVtable {
    pub clone:
        unsafe fn(*const StoreBitFieldInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut StoreBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreBitFieldInstruction),
    pub delete: unsafe fn(*mut StoreBitFieldInstruction),
    pub type_instruction: unsafe fn(*const StoreBitFieldInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const StoreBitFieldInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const StoreBitFieldInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const StoreBitFieldInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for StoreBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreBitFieldInstruction) { StoreBitFieldInstruction::destroy(&*this) }
}

pub static STORE_BIT_FIELD_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<StoreBitFieldInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STORE_BIT_FIELD_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: StoreBitFieldInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_store_bit_field_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<StoreBitFieldInstruction>,
) -> Ptr<ostream> {
    print_string(
        print_str(
            rt::ok!(print_type(print_str(os, c"StoreBitField ".p()), instruction.bit_field_struct_type)),
            c", ".p(),
        ),
        instruction.bit_field.name_and_type.name.p(),
    );
    if instruction.starts_as_zero {
        print_str(os, c", starts_as_zero".p());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<StoreBitFieldInstruction>: op_shl(os: Self, instruction: Ptr<StoreBitFieldInstruction>) -> Self = print_store_bit_field_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstruction {
    pub base: InstructionBase,
    pub intrinsic: Ptr<Intrinsic>,
    pub specialization_types: TypeVector,
    pub constexpr_arguments: vector<string, allocator<string>>,
}

rt::derives!(CallIntrinsicInstruction, base: InstructionBase);

impl CallIntrinsicInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            intrinsic: other.intrinsic,
            specialization_types: TypeVector::new_move(other.specialization_types.p()),
            constexpr_arguments: vector::new_move(other.constexpr_arguments.p()),
        };
        this.vptr = Ptr::new(rt::table!(CALL_INTRINSIC_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            intrinsic: other.intrinsic,
            specialization_types: TypeVector::new_copy_2(other.specialization_types.p()),
            constexpr_arguments: vector::new_copy_3(other.constexpr_arguments.p()),
        };
        this.vptr = Ptr::new(rt::table!(CALL_INTRINSIC_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_call_intrinsic_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().intrinsic = other.intrinsic;
        self.specialization_types.assign_value_2(other.specialization_types.p());
        self.constexpr_arguments.assign_value_vector_3(other.constexpr_arguments.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_INTRINSIC_INSTRUCTION_VTABLE));
        self.constexpr_arguments.destroy_4();
        self.specialization_types.destroy_3();
        InstructionBase::destroy(self);
    }
}

rt::forward!(CallIntrinsicInstruction as NewMove: new_move(other: Ptr<CallIntrinsicInstruction>) -> Self = Self::new_move);

impl CallIntrinsicInstruction {
    #[inline]
    pub unsafe fn new(
        intrinsic: Ptr<Intrinsic>,
        specialization_types: Ptr<TypeVector>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            intrinsic,
            specialization_types: TypeVector::new_move(specialization_types),
            constexpr_arguments: vector::new_copy_3(constexpr_arguments),
        };
        this.vptr = Ptr::new(rt::table!(CALL_INTRINSIC_INSTRUCTION_VTABLE));
        this
    }
}

pub static CALL_INTRINSIC_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24CallIntrinsicInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstructionVtable {
    pub clone:
        unsafe fn(*const CallIntrinsicInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallIntrinsicInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallIntrinsicInstruction),
    pub delete: unsafe fn(*mut CallIntrinsicInstruction),
    pub type_instruction: unsafe fn(*const CallIntrinsicInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallIntrinsicInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallIntrinsicInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallIntrinsicInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIntrinsicInstruction) { CallIntrinsicInstruction::destroy(&*this) }
}

pub static CALL_INTRINSIC_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallIntrinsicInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_INTRINSIC_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallIntrinsicInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstruction {
    pub base: InstructionBase,
    pub macro_: Ptr<Macro>,
    pub constexpr_arguments: vector<string, allocator<string>>,
    pub catch_block: optional_2<Ptr<Block>>,
}

rt::derives!(CallCsaMacroInstruction, base: InstructionBase);

impl CallCsaMacroInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            macro_: other.macro_,
            constexpr_arguments: vector::new_move(other.constexpr_arguments.p()),
            catch_block: other.catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            macro_: other.macro_,
            constexpr_arguments: vector::new_copy_3(other.constexpr_arguments.p()),
            catch_block: other.catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_call_csa_macro_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().macro_ = other.macro_;
        self.constexpr_arguments.assign_value_vector_3(other.constexpr_arguments.p());
        self.m().catch_block = other.catch_block;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_INSTRUCTION_VTABLE));
        self.constexpr_arguments.destroy_4();
        InstructionBase::destroy(self);
    }
}

rt::forward!(CallCsaMacroInstruction as NewMove: new_move(other: Ptr<CallCsaMacroInstruction>) -> Self = Self::new_move);

impl CallCsaMacroInstruction {
    #[inline]
    pub unsafe fn new(
        macro_: Ptr<Macro>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
        catch_block: optional_2<Ptr<Block>>,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            macro_,
            constexpr_arguments: vector::new_copy_3(constexpr_arguments),
            catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        if self.catch_block.to_bool() {
            block_list.push_back_copy_4(*self.catch_block.deref());
        }
    }
}

pub static CALL_CSA_MACRO_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23CallCsaMacroInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstructionVtable {
    pub clone:
        unsafe fn(*const CallCsaMacroInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallCsaMacroInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroInstruction),
    pub type_instruction: unsafe fn(*const CallCsaMacroInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallCsaMacroInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallCsaMacroInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallCsaMacroInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroInstruction) { CallCsaMacroInstruction::destroy(&*this) }
}

pub static CALL_CSA_MACRO_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallCsaMacroInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_CSA_MACRO_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallCsaMacroInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstruction {
    pub base: InstructionBase,
    pub macro_: Ptr<Macro>,
    pub constexpr_arguments: vector<string, allocator<string>>,
    pub return_continuation: optional_2<Ptr<Block>>,
    pub label_blocks: vector<Ptr<Block>, allocator<Ptr<Block>>>,
    pub catch_block: optional_2<Ptr<Block>>,
}

rt::derives!(CallCsaMacroAndBranchInstruction, base: InstructionBase);

impl CallCsaMacroAndBranchInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            macro_: other.macro_,
            constexpr_arguments: vector::new_move(other.constexpr_arguments.p()),
            return_continuation: other.return_continuation,
            label_blocks: vector::new_move(other.label_blocks.p()),
            catch_block: other.catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            macro_: other.macro_,
            constexpr_arguments: vector::new_copy_3(other.constexpr_arguments.p()),
            return_continuation: other.return_continuation,
            label_blocks: vector::new_copy_2(other.label_blocks.p()),
            catch_block: other.catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_call_csa_macro_and_branch_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().macro_ = other.macro_;
        self.constexpr_arguments.assign_value_vector_3(other.constexpr_arguments.p());
        self.m().return_continuation = other.return_continuation;
        self.label_blocks.assign_value_2(other.label_blocks.p());
        self.m().catch_block = other.catch_block;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE));
        self.label_blocks.destroy_3();
        self.constexpr_arguments.destroy_4();
        InstructionBase::destroy(self);
    }
}

rt::forward!(CallCsaMacroAndBranchInstruction as NewMove: new_move(other: Ptr<CallCsaMacroAndBranchInstruction>) -> Self = Self::new_move);

impl CallCsaMacroAndBranchInstruction {
    #[inline]
    pub unsafe fn new(
        macro_: Ptr<Macro>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
        return_continuation: optional_2<Ptr<Block>>,
        label_blocks: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>,
        catch_block: optional_2<Ptr<Block>>,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            macro_,
            constexpr_arguments: vector::new_copy_3(constexpr_arguments),
            return_continuation,
            label_blocks: vector::new_copy_2(label_blocks),
            catch_block,
        };
        this.vptr = Ptr::new(rt::table!(CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        if self.catch_block.to_bool() {
            block_list.push_back_copy_4(*self.catch_block.deref());
        }
        if self.return_continuation.to_bool() {
            block_list.push_back_copy_4(*self.return_continuation.deref());
        }
        for block in rt::values(self.label_blocks.begin().__i, self.label_blocks.end().__i) {
            block_list.push_back_copy_4(block);
        }
    }
}

pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque32CallCsaMacroAndBranchInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstructionVtable {
    pub clone: unsafe fn(
        *const CallCsaMacroAndBranchInstruction,
    ) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallCsaMacroAndBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub type_instruction:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallCsaMacroAndBranchInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroAndBranchInstruction) { CallCsaMacroAndBranchInstruction::destroy(&*this) }
}

pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_VTABLE: rt::Const<(
    rt::VTable<CallCsaMacroAndBranchInstructionVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: CallCsaMacroAndBranchInstructionVtable {
        clone: |p0| unsafe { (*p0).clone() },
        assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
        recompute_definition_locations: |p0, p1, p2| unsafe {
            (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
        },
        is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstruction {
    pub base: InstructionBase,
    pub macro_: Ptr<Macro>,
    pub result_type: Ptr<Type>,
    pub constexpr_arguments: vector<string, allocator<string>>,
}

rt::derives!(MakeLazyNodeInstruction, base: InstructionBase);

impl MakeLazyNodeInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            macro_: other.macro_,
            result_type: other.result_type,
            constexpr_arguments: vector::new_move(other.constexpr_arguments.p()),
        };
        this.vptr = Ptr::new(rt::table!(MAKE_LAZY_NODE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            macro_: other.macro_,
            result_type: other.result_type,
            constexpr_arguments: vector::new_copy_3(other.constexpr_arguments.p()),
        };
        this.vptr = Ptr::new(rt::table!(MAKE_LAZY_NODE_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_make_lazy_node_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().macro_ = other.macro_;
        self.m().result_type = other.result_type;
        self.constexpr_arguments.assign_value_vector_3(other.constexpr_arguments.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MAKE_LAZY_NODE_INSTRUCTION_VTABLE));
        self.constexpr_arguments.destroy_4();
        InstructionBase::destroy(self);
    }
}

rt::forward!(MakeLazyNodeInstruction as NewMove: new_move(other: Ptr<MakeLazyNodeInstruction>) -> Self = Self::new_move);

impl MakeLazyNodeInstruction {
    #[inline]
    pub unsafe fn new(
        macro_: Ptr<Macro>,
        result_type: Ptr<Type>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            macro_,
            result_type,
            constexpr_arguments: vector::new_move(constexpr_arguments),
        };
        this.vptr = Ptr::new(rt::table!(MAKE_LAZY_NODE_INSTRUCTION_VTABLE));
        this
    }
}

pub static MAKE_LAZY_NODE_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23MakeLazyNodeInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstructionVtable {
    pub clone:
        unsafe fn(*const MakeLazyNodeInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut MakeLazyNodeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut MakeLazyNodeInstruction),
    pub delete: unsafe fn(*mut MakeLazyNodeInstruction),
    pub type_instruction: unsafe fn(*const MakeLazyNodeInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const MakeLazyNodeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const MakeLazyNodeInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const MakeLazyNodeInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for MakeLazyNodeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut MakeLazyNodeInstruction) { MakeLazyNodeInstruction::destroy(&*this) }
}

pub static MAKE_LAZY_NODE_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<MakeLazyNodeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: MAKE_LAZY_NODE_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: MakeLazyNodeInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstruction {
    pub vptr: Ptr<rt::Table>,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub builtin: Ptr<Builtin>,
    pub argc: usize,
    pub catch_block: optional_2<Ptr<Block>>,
}

impl CallBuiltinInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.builtin = other.builtin;
        this.argc = other.argc;
        this.catch_block = other.catch_block;
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.builtin = other.builtin;
        this.argc = other.argc;
        this.catch_block = other.catch_block;
        this
    }

    #[inline]
    pub unsafe fn assign_call_builtin_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().is_tailcall = other.is_tailcall;
        self.m().builtin = other.builtin;
        self.m().argc = other.argc;
        self.m().catch_block = other.catch_block;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(CallBuiltinInstruction as NewMove: new_move(other: Ptr<CallBuiltinInstruction>) -> Self = Self::new_move);

impl CallBuiltinInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { self.is_tailcall }

    #[inline]
    pub unsafe fn new(
        is_tailcall: bool,
        builtin: Ptr<Builtin>,
        argc: usize,
        catch_block: optional_2<Ptr<Block>>,
    ) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new();
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_INSTRUCTION_VTABLE));
        this.is_tailcall = is_tailcall;
        this.builtin = builtin;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        if self.catch_block.to_bool() {
            block_list.push_back_copy_4(*self.catch_block.deref());
        }
    }
}

pub static CALL_BUILTIN_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22CallBuiltinInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstructionVtable {
    pub clone: unsafe fn(*const CallBuiltinInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallBuiltinInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinInstruction),
    pub delete: unsafe fn(*mut CallBuiltinInstruction),
    pub type_instruction: unsafe fn(*const CallBuiltinInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallBuiltinInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallBuiltinInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallBuiltinInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinInstruction) { CallBuiltinInstruction::destroy(&*this) }
}

pub static CALL_BUILTIN_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallBuiltinInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_BUILTIN_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallBuiltinInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
        },
    },));

rt::derives!(CallBuiltinInstruction as InstructionBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstruction {
    pub vptr: Ptr<rt::Table>,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub type_: Ptr<BuiltinPointerType>,
    pub argc: usize,
}

impl CallBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { vptr: Ptr::null(), pos: rt::room!(SourcePosition), is_tailcall: false, type_: Ptr::null(), argc: 0 };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.type_ = other.type_;
        this.argc = other.argc;
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { vptr: Ptr::null(), pos: rt::room!(SourcePosition), is_tailcall: false, type_: Ptr::null(), argc: 0 };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.type_ = other.type_;
        this.argc = other.argc;
        this
    }

    #[inline]
    pub unsafe fn assign_call_builtin_pointer_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().is_tailcall = other.is_tailcall;
        self.m().type_ = other.type_;
        self.m().argc = other.argc;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(CallBuiltinPointerInstruction as NewMove: new_move(other: Ptr<CallBuiltinPointerInstruction>) -> Self = Self::new_move);

impl CallBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { self.is_tailcall }

    #[inline]
    pub unsafe fn new(is_tailcall: bool, type_: Ptr<BuiltinPointerType>, argc: usize) -> Self {
        let mut this =
            Self { vptr: Ptr::null(), pos: rt::room!(SourcePosition), is_tailcall: false, type_: Ptr::null(), argc: 0 };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new();
        this.vptr = Ptr::new(rt::table!(CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE));
        this.is_tailcall = is_tailcall;
        this.type_ = type_;
        this.argc = argc;
        this
    }
}

pub static CALL_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque29CallBuiltinPointerInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstructionVtable {
    pub clone:
        unsafe fn(*const CallBuiltinPointerInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub type_instruction: unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallBuiltinPointerInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinPointerInstruction) { CallBuiltinPointerInstruction::destroy(&*this) }
}

pub static CALL_BUILTIN_POINTER_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallBuiltinPointerInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_BUILTIN_POINTER_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallBuiltinPointerInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

rt::derives!(CallBuiltinPointerInstruction as InstructionBase);

#[inline]
pub unsafe fn print_call_builtin_pointer_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallBuiltinPointerInstruction>,
) -> Ptr<ostream> {
    print_str(
        rt::ok!(print_type(print_str(os, c"CallBuiltinPointer ".p()), instruction.type_.cast())),
        c", argc: ".p(),
    )
    .shl_usize(instruction.argc);
    if instruction.is_tailcall {
        print_str(os, c", is_tailcall".p());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<CallBuiltinPointerInstruction>: op_shl(os: Self, instruction: Ptr<CallBuiltinPointerInstruction>) -> Self = print_call_builtin_pointer_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstruction {
    pub vptr: Ptr<rt::Table>,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub runtime_function: Ptr<RuntimeFunction>,
    pub argc: usize,
    pub catch_block: optional_2<Ptr<Block>>,
}

impl CallRuntimeInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_RUNTIME_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.runtime_function = other.runtime_function;
        this.argc = other.argc;
        this.catch_block = other.catch_block;
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(CALL_RUNTIME_INSTRUCTION_VTABLE));
        this.is_tailcall = other.is_tailcall;
        this.runtime_function = other.runtime_function;
        this.argc = other.argc;
        this.catch_block = other.catch_block;
        this
    }

    #[inline]
    pub unsafe fn assign_call_runtime_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().is_tailcall = other.is_tailcall;
        self.m().runtime_function = other.runtime_function;
        self.m().argc = other.argc;
        self.m().catch_block = other.catch_block;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(CallRuntimeInstruction as NewMove: new_move(other: Ptr<CallRuntimeInstruction>) -> Self = Self::new_move);

impl CallRuntimeInstruction {
    #[inline]
    pub unsafe fn new(
        is_tailcall: bool,
        runtime_function: Ptr<RuntimeFunction>,
        argc: usize,
        catch_block: optional_2<Ptr<Block>>,
    ) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: Ptr::null(),
            argc: 0,
            catch_block: rt::room!(optional_2<Ptr<Block>>),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new();
        this.vptr = Ptr::new(rt::table!(CALL_RUNTIME_INSTRUCTION_VTABLE));
        this.is_tailcall = is_tailcall;
        this.runtime_function = runtime_function;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        if self.catch_block.to_bool() {
            block_list.push_back_copy_4(*self.catch_block.deref());
        }
    }
}

pub static CALL_RUNTIME_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22CallRuntimeInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstructionVtable {
    pub clone: unsafe fn(*const CallRuntimeInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut CallRuntimeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallRuntimeInstruction),
    pub delete: unsafe fn(*mut CallRuntimeInstruction),
    pub type_instruction: unsafe fn(*const CallRuntimeInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const CallRuntimeInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const CallRuntimeInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const CallRuntimeInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeInstruction) { CallRuntimeInstruction::destroy(&*this) }
}

pub static CALL_RUNTIME_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<CallRuntimeInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_RUNTIME_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallRuntimeInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
        },
    },));

rt::derives!(CallRuntimeInstruction as InstructionBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstruction {
    pub base: InstructionBase,
    pub if_true: Ptr<Block>,
    pub if_false: Ptr<Block>,
}

rt::derives!(BranchInstruction, base: InstructionBase);

impl BranchInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.base.p()), if_true: other.if_true, if_false: other.if_false };
        this.vptr = Ptr::new(rt::table!(BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.cast()), if_true: other.if_true, if_false: other.if_false };
        this.vptr = Ptr::new(rt::table!(BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_branch_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().if_true = other.if_true;
        self.m().if_false = other.if_false;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(BranchInstruction as NewMove: new_move(other: Ptr<BranchInstruction>) -> Self = Self::new_move);

impl BranchInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        block_list.push_back_copy_4(self.if_true);
        block_list.push_back_copy_4(self.if_false);
    }

    #[inline]
    pub unsafe fn new(if_true: Ptr<Block>, if_false: Ptr<Block>) -> Self {
        let mut this = Self { base: InstructionBase::new(), if_true, if_false };
        this.vptr = Ptr::new(rt::table!(BRANCH_INSTRUCTION_VTABLE));
        this
    }
}

pub static BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17BranchInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstructionVtable {
    pub clone: unsafe fn(*const BranchInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut BranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut BranchInstruction),
    pub delete: unsafe fn(*mut BranchInstruction),
    pub type_instruction: unsafe fn(*const BranchInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const BranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const BranchInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const BranchInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for BranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchInstruction) { BranchInstruction::destroy(&*this) }
}

pub static BRANCH_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<BranchInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BRANCH_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BranchInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstruction {
    pub base: InstructionBase,
    pub condition: string,
    pub if_true: Ptr<Block>,
    pub if_false: Ptr<Block>,
}

rt::derives!(ConstexprBranchInstruction, base: InstructionBase);

impl ConstexprBranchInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            condition: string::new_move(other.condition.p()),
            if_true: other.if_true,
            if_false: other.if_false,
        };
        this.vptr = Ptr::new(rt::table!(CONSTEXPR_BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            condition: string::new_copy(other.condition.p()),
            if_true: other.if_true,
            if_false: other.if_false,
        };
        this.vptr = Ptr::new(rt::table!(CONSTEXPR_BRANCH_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_constexpr_branch_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.condition.assign_str_str_2(other.condition.p());
        self.m().if_true = other.if_true;
        self.m().if_false = other.if_false;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONSTEXPR_BRANCH_INSTRUCTION_VTABLE));
        self.condition.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(ConstexprBranchInstruction as NewMove: new_move(other: Ptr<ConstexprBranchInstruction>) -> Self = Self::new_move);

impl ConstexprBranchInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        block_list.push_back_copy_4(self.if_true);
        block_list.push_back_copy_4(self.if_false);
    }

    #[inline]
    pub unsafe fn new(condition: Ptr<string>, if_true: Ptr<Block>, if_false: Ptr<Block>) -> Self {
        let mut this = Self { base: InstructionBase::new(), condition: string::new_copy(condition), if_true, if_false };
        this.vptr = Ptr::new(rt::table!(CONSTEXPR_BRANCH_INSTRUCTION_VTABLE));
        this
    }
}

pub static CONSTEXPR_BRANCH_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ConstexprBranchInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstructionVtable {
    pub clone:
        unsafe fn(*const ConstexprBranchInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut ConstexprBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ConstexprBranchInstruction),
    pub delete: unsafe fn(*mut ConstexprBranchInstruction),
    pub type_instruction: unsafe fn(*const ConstexprBranchInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const ConstexprBranchInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const ConstexprBranchInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const ConstexprBranchInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for ConstexprBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstexprBranchInstruction) { ConstexprBranchInstruction::destroy(&*this) }
}

pub static CONSTEXPR_BRANCH_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<ConstexprBranchInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CONSTEXPR_BRANCH_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ConstexprBranchInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstruction {
    pub base: InstructionBase,
    pub destination: Ptr<Block>,
}

rt::derives!(GotoInstruction, base: InstructionBase);

impl GotoInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), destination: other.destination };
        this.vptr = Ptr::new(rt::table!(GOTO_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), destination: other.destination };
        this.vptr = Ptr::new(rt::table!(GOTO_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_goto_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().destination = other.destination;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(GotoInstruction as NewMove: new_move(other: Ptr<GotoInstruction>) -> Self = Self::new_move);

impl GotoInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }

    #[inline]
    pub unsafe fn append_successor_blocks(&self, block_list: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>) {
        block_list.push_back_copy_4(self.destination);
    }

    #[inline]
    pub unsafe fn new(destination: Ptr<Block>) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination };
        this.vptr = Ptr::new(rt::table!(GOTO_INSTRUCTION_VTABLE));
        this
    }
}

pub static GOTO_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15GotoInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstructionVtable {
    pub clone: unsafe fn(*const GotoInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut GotoInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoInstruction),
    pub delete: unsafe fn(*mut GotoInstruction),
    pub type_instruction: unsafe fn(*const GotoInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const GotoInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const GotoInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const GotoInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for GotoInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoInstruction) { GotoInstruction::destroy(&*this) }
}

pub static GOTO_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<GotoInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GOTO_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GotoInstructionVtable {
        clone: |p0| unsafe { (*p0).clone() },
        assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
        recompute_definition_locations: |p0, p1, p2| unsafe {
            (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
        },
        is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe { (*p0).append_successor_blocks(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstruction {
    pub base: InstructionBase,
    pub destination: string,
    pub variable_names: vector<string, allocator<string>>,
}

rt::derives!(GotoExternalInstruction, base: InstructionBase);

impl GotoExternalInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.base.p()),
            destination: string::new_move(other.destination.p()),
            variable_names: vector::new_move(other.variable_names.p()),
        };
        this.vptr = Ptr::new(rt::table!(GOTO_EXTERNAL_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: InstructionBase::new_copy(other.cast()),
            destination: string::new_copy(other.destination.p()),
            variable_names: vector::new_copy_3(other.variable_names.p()),
        };
        this.vptr = Ptr::new(rt::table!(GOTO_EXTERNAL_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_goto_external_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.destination.assign_str_str_2(other.destination.p());
        self.variable_names.assign_value_vector_3(other.variable_names.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GOTO_EXTERNAL_INSTRUCTION_VTABLE));
        self.variable_names.destroy_4();
        self.destination.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(GotoExternalInstruction as NewMove: new_move(other: Ptr<GotoExternalInstruction>) -> Self = Self::new_move);

impl GotoExternalInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }

    #[inline]
    pub unsafe fn new(destination: Ptr<string>, variable_names: Ptr<vector<string, allocator<string>>>) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            destination: string::new_move(destination),
            variable_names: vector::new_move(variable_names),
        };
        this.vptr = Ptr::new(rt::table!(GOTO_EXTERNAL_INSTRUCTION_VTABLE));
        this
    }
}

pub static GOTO_EXTERNAL_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23GotoExternalInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstructionVtable {
    pub clone:
        unsafe fn(*const GotoExternalInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut GotoExternalInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoExternalInstruction),
    pub delete: unsafe fn(*mut GotoExternalInstruction),
    pub type_instruction: unsafe fn(*const GotoExternalInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const GotoExternalInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const GotoExternalInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const GotoExternalInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for GotoExternalInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoExternalInstruction) { GotoExternalInstruction::destroy(&*this) }
}

pub static GOTO_EXTERNAL_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<GotoExternalInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GOTO_EXTERNAL_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: GotoExternalInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_goto_external_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<GotoExternalInstruction>,
) -> Ptr<ostream> {
    print_string(print_str(os, c"GotoExternal ".p()), instruction.destination.p());
    for name in rt::each(instruction.variable_names.begin().__i, instruction.variable_names.end().__i) {
        print_string(print_str(os, c", ".p()), name);
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<GotoExternalInstruction>: op_shl(os: Self, instruction: Ptr<GotoExternalInstruction>) -> Self = print_goto_external_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstruction {
    pub base: InstructionBase,
    /// How many values to return.
    pub count: usize,
}

rt::derives!(ReturnInstruction, base: InstructionBase);

impl ReturnInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.base.p()), count: other.count };
        this.vptr = Ptr::new(rt::table!(RETURN_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), count: other.count };
        this.vptr = Ptr::new(rt::table!(RETURN_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_return_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().count = other.count;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(ReturnInstruction as NewMove: new_move(other: Ptr<ReturnInstruction>) -> Self = Self::new_move);

impl ReturnInstruction {
    #[inline]
    pub unsafe fn new(count: usize) -> Self {
        let mut this = Self { base: InstructionBase::new(), count };
        this.vptr = Ptr::new(rt::table!(RETURN_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { true }
}

pub static RETURN_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ReturnInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstructionVtable {
    pub clone: unsafe fn(*const ReturnInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut ReturnInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ReturnInstruction),
    pub delete: unsafe fn(*mut ReturnInstruction),
    pub type_instruction: unsafe fn(*const ReturnInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const ReturnInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const ReturnInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const ReturnInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for ReturnInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnInstruction) { ReturnInstruction::destroy(&*this) }
}

pub static RETURN_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<ReturnInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RETURN_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ReturnInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_return_instruction(os: Ptr<ostream>, instruction: Ptr<ReturnInstruction>) -> Ptr<ostream> {
    print_str(os, c"Return count: ".p()).shl_usize(instruction.count)
}

rt::forward!(Ptr<ostream> as OpShl<ReturnInstruction>: op_shl(os: Self, instruction: Ptr<ReturnInstruction>) -> Self = print_return_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstruction {
    pub base: InstructionBase,
    pub message: string,
}

rt::derives!(PrintErrorInstruction, base: InstructionBase);

impl PrintErrorInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.base.p()), message: string::new_move(other.message.p()) };
        this.vptr = Ptr::new(rt::table!(PRINT_ERROR_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.cast()), message: string::new_copy(other.message.p()) };
        this.vptr = Ptr::new(rt::table!(PRINT_ERROR_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_print_error_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.message.assign_str_str_2(other.message.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PRINT_ERROR_INSTRUCTION_VTABLE));
        self.message.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(PrintErrorInstruction as NewMove: new_move(other: Ptr<PrintErrorInstruction>) -> Self = Self::new_move);

impl PrintErrorInstruction {
    #[inline]
    pub unsafe fn new(message: Ptr<string>) -> Self {
        let mut this = Self { base: InstructionBase::new(), message: string::new_move(message) };
        this.vptr = Ptr::new(rt::table!(PRINT_ERROR_INSTRUCTION_VTABLE));
        this
    }
}

pub static PRINT_ERROR_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21PrintErrorInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstructionVtable {
    pub clone: unsafe fn(*const PrintErrorInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut PrintErrorInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PrintErrorInstruction),
    pub delete: unsafe fn(*mut PrintErrorInstruction),
    pub type_instruction: unsafe fn(*const PrintErrorInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const PrintErrorInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const PrintErrorInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const PrintErrorInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for PrintErrorInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrintErrorInstruction) { PrintErrorInstruction::destroy(&*this) }
}

pub static PRINT_ERROR_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<PrintErrorInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PRINT_ERROR_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PrintErrorInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_print_error_instruction(os: Ptr<ostream>, instruction: Ptr<PrintErrorInstruction>) -> Ptr<ostream> {
    rt::temp!(t, string);
    print_string(print_str(os, c"PrintConstantString ".p()), {
        string_literal_quote(t.p(), instruction.message.p());
        t.live()
    })
}

rt::forward!(Ptr<ostream> as OpShl<PrintErrorInstruction>: op_shl(os: Self, instruction: Ptr<PrintErrorInstruction>) -> Self = print_print_error_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstruction {
    pub vptr: Ptr<rt::Table>,
    pub pos: SourcePosition,
    pub kind: AbortInstructionKind,
    pub message: string,
}

impl AbortInstruction {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            kind: AbortInstructionKind::DebugBreak,
            message: rt::room!(string),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());

        this.vptr = Ptr::new(rt::table!(ABORT_INSTRUCTION_VTABLE));
        this.kind = other.kind;
        this.message = string::new_copy(other.message.p());
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            kind: AbortInstructionKind::DebugBreak,
            message: rt::room!(string),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new_copy(other.cast());
        this.vptr = Ptr::new(rt::table!(ABORT_INSTRUCTION_VTABLE));
        this.kind = other.kind;
        this.message = string::new_move(other.message.p());
        this
    }

    #[inline]
    pub unsafe fn assign_abort_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().kind = other.kind;
        self.message.assign_str_str_2(other.message.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ABORT_INSTRUCTION_VTABLE));
        self.message.destroy();
        InstructionBase::destroy(self);
    }
}

rt::forward!(AbortInstruction as NewMove: new_move(other: Ptr<AbortInstruction>) -> Self = Self::new_move);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbortInstructionKind {
    DebugBreak,
    Unreachable,
    AssertionFailure,
}

impl AbortInstruction {
    #[inline]
    pub unsafe fn is_block_terminator(&self) -> bool { !matches!(self.kind, AbortInstructionKind::DebugBreak) }

    #[inline]
    pub unsafe fn new(kind: AbortInstructionKind, message: Ptr<string>) -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            pos: rt::room!(SourcePosition),
            kind: AbortInstructionKind::DebugBreak,
            message: rt::room!(string),
        };
        *this.p().cast::<InstructionBase>().m() = InstructionBase::new();

        this.vptr = Ptr::new(rt::table!(ABORT_INSTRUCTION_VTABLE));
        this.kind = kind;
        this.message = string::new_move(message);
        this
    }

    #[inline]
    pub unsafe fn kind_to_string(kind: AbortInstructionKind) -> Ptr<i8> {
        match kind {
            AbortInstructionKind::DebugBreak => c"kDebugBreak".p(),
            AbortInstructionKind::Unreachable => c"kUnreachable".p(),
            AbortInstructionKind::AssertionFailure => c"kAssertionFailure".p(),
        }
    }
}

pub static ABORT_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16AbortInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstructionVtable {
    pub clone: unsafe fn(*const AbortInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut AbortInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut AbortInstruction),
    pub delete: unsafe fn(*mut AbortInstruction),
    pub type_instruction: unsafe fn(*const AbortInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const AbortInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const AbortInstruction) -> bool,
    pub append_successor_blocks: unsafe fn(*const AbortInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for AbortInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortInstruction) { AbortInstruction::destroy(&*this) }
}

pub static ABORT_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<AbortInstructionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ABORT_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: AbortInstructionVtable {
        clone: |p0| unsafe { (*p0).clone() },
        assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
        recompute_definition_locations: |p0, p1, p2| unsafe {
            (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
        },
        is_block_terminator: |p0| unsafe { (*p0).is_block_terminator() },
        append_successor_blocks: |p0, p1| unsafe {
            Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
        },
    },
},));

rt::derives!(AbortInstruction as InstructionBase);

#[inline]
pub unsafe fn print_abort_instruction(os: Ptr<ostream>, instruction: Ptr<AbortInstruction>) -> Ptr<ostream> {
    rt::temp!(t, string);
    print_string(
        print_str(
            print_str(print_str(os, c"Abort ".p()), AbortInstruction::kind_to_string(instruction.kind)),
            c", ".p(),
        ),
        {
            string_literal_quote(t.p(), instruction.message.p());
            t.live()
        },
    )
}

rt::forward!(Ptr<ostream> as OpShl<AbortInstruction>: op_shl(os: Self, instruction: Ptr<AbortInstruction>) -> Self = print_abort_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstruction {
    pub base: InstructionBase,
    pub destination_type: Ptr<Type>,
}

rt::derives!(UnsafeCastInstruction, base: InstructionBase);

impl UnsafeCastInstruction {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: InstructionBase::new_copy(other.base.p()), destination_type: other.destination_type };
        this.vptr = Ptr::new(rt::table!(UNSAFE_CAST_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: InstructionBase::new_copy(other.cast()), destination_type: other.destination_type };
        this.vptr = Ptr::new(rt::table!(UNSAFE_CAST_INSTRUCTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_unsafe_cast_instruction(&self, other: Ptr<Self>) -> Ptr<Self> {
        InstructionBase::assign_2(self, other.cast());
        self.m().destination_type = other.destination_type;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionBase::destroy(self); }
}

rt::forward!(UnsafeCastInstruction as NewMove: new_move(other: Ptr<UnsafeCastInstruction>) -> Self = Self::new_move);

impl UnsafeCastInstruction {
    #[inline]
    pub unsafe fn new(destination_type: Ptr<Type>) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination_type };
        this.vptr = Ptr::new(rt::table!(UNSAFE_CAST_INSTRUCTION_VTABLE));
        this
    }
}

pub static UNSAFE_CAST_INSTRUCTION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21UnsafeCastInstructionE",
        INSTRUCTION_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstructionVtable {
    pub clone: unsafe fn(*const UnsafeCastInstruction) -> unique_ptr<InstructionBase, default_delete<InstructionBase>>,
    pub assign: unsafe fn(*mut UnsafeCastInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut UnsafeCastInstruction),
    pub delete: unsafe fn(*mut UnsafeCastInstruction),
    pub type_instruction: unsafe fn(*const UnsafeCastInstruction, *mut Stack<Ptr<Type>>, *mut ControlFlowGraph),
    pub recompute_definition_locations:
        unsafe fn(*const UnsafeCastInstruction, *mut Stack<DefinitionLocation>, *mut Worklist),
    pub is_block_terminator: unsafe fn(*const UnsafeCastInstruction) -> bool,
    pub append_successor_blocks:
        unsafe fn(*const UnsafeCastInstruction, *mut vector<Ptr<Block>, allocator<Ptr<Block>>>),
}

impl rt::Destroy for UnsafeCastInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeCastInstruction) { UnsafeCastInstruction::destroy(&*this) }
}

pub static UNSAFE_CAST_INSTRUCTION_VTABLE: rt::Const<(rt::VTable<UnsafeCastInstructionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: UNSAFE_CAST_INSTRUCTION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: UnsafeCastInstructionVtable {
            clone: |p0| unsafe { (*p0).clone() },
            assign: |p0, p1| unsafe { (*p0).assign(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_instruction: |p0, p1, p2| unsafe { (*p0).type_instruction(Ptr::new(p1), Ptr::new(p2)) },
            recompute_definition_locations: |p0, p1, p2| unsafe {
                (*p0).recompute_definition_locations(Ptr::new(p1), Ptr::new(p2))
            },
            is_block_terminator: |p0| unsafe { Ptr::new(p0 as *mut InstructionBase).is_block_terminator() },
            append_successor_blocks: |p0, p1| unsafe {
                Ptr::new(p0 as *mut InstructionBase).append_successor_blocks(Ptr::new(p1))
            },
        },
    },));

#[inline]
pub unsafe fn print_unsafe_cast_instruction(os: Ptr<ostream>, instruction: Ptr<UnsafeCastInstruction>) -> Ptr<ostream> {
    rt::ok!(print_type(print_str(os, c"UnsafeCast ".p()), instruction.destination_type))
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<UnsafeCastInstruction>: op_shl(os: Self, instruction: Ptr<UnsafeCastInstruction>) -> Self = print_unsafe_cast_instruction);

impl AbortInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_abort_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static ABORT_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::AbortInstruction);

impl BranchInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_branch_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::BranchInstruction);

impl CallBuiltinInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_call_builtin_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_BUILTIN_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallBuiltinInstruction);

impl CallBuiltinPointerInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) {
        self.assign_call_builtin_pointer_instruction(other.cast());
    }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_BUILTIN_POINTER_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallBuiltinPointerInstruction);

impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) {
        self.assign_call_csa_macro_and_branch_instruction(other.cast());
    }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallCsaMacroAndBranchInstruction);

impl CallCsaMacroInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_call_csa_macro_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_CSA_MACRO_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallCsaMacroInstruction);

impl CallIntrinsicInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_call_intrinsic_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_INTRINSIC_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallIntrinsicInstruction);

impl CallRuntimeInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_call_runtime_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CALL_RUNTIME_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::CallRuntimeInstruction);

impl ConstexprBranchInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_constexpr_branch_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static CONSTEXPR_BRANCH_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::ConstexprBranchInstruction);

impl DeleteRangeInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_delete_range_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static DELETE_RANGE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::DeleteRangeInstruction);

impl GotoExternalInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_goto_external_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static GOTO_EXTERNAL_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::GotoExternalInstruction);

impl GotoInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_goto_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static GOTO_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::GotoInstruction);

impl LoadBitFieldInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_load_bit_field_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static LOAD_BIT_FIELD_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::LoadBitFieldInstruction);

impl LoadReferenceInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_load_reference_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static LOAD_REFERENCE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::LoadReferenceInstruction);

impl MakeLazyNodeInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_make_lazy_node_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static MAKE_LAZY_NODE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::MakeLazyNodeInstruction);

impl NamespaceConstantInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) {
        self.assign_namespace_constant_instruction(other.cast());
    }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static NAMESPACE_CONSTANT_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::NamespaceConstantInstruction);

impl PeekInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_peek_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static PEEK_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::PeekInstruction);

impl PokeInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_poke_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static POKE_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::PokeInstruction);

impl PrintErrorInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_print_error_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static PRINT_ERROR_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PrintErrorInstruction);

impl PushBuiltinPointerInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) {
        self.assign_push_builtin_pointer_instruction(other.cast());
    }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static PUSH_BUILTIN_POINTER_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PushBuiltinPointerInstruction);

impl PushUninitializedInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) {
        self.assign_push_uninitialized_instruction(other.cast());
    }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static PUSH_UNINITIALIZED_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::PushUninitializedInstruction);

impl ReturnInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_return_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static RETURN_INSTRUCTION_KIND: rt::Const<InstructionKind> = rt::Const::new(InstructionKind::ReturnInstruction);

impl StoreBitFieldInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_store_bit_field_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static STORE_BIT_FIELD_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::StoreBitFieldInstruction);

impl StoreReferenceInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_store_reference_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static STORE_REFERENCE_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::StoreReferenceInstruction);

impl UnsafeCastInstruction {
    pub unsafe fn assign(&self, other: Ptr<InstructionBase>) { self.assign_unsafe_cast_instruction(other.cast()); }

    pub unsafe fn clone(&self) -> unique_ptr<InstructionBase, default_delete<InstructionBase>> {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast(),
        )
    }
}

pub static UNSAFE_CAST_INSTRUCTION_KIND: rt::Const<InstructionKind> =
    rt::Const::new(InstructionKind::UnsafeCastInstruction);

rt::forward!(AbortInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &ABORT_INSTRUCTION_KIND);
rt::forward!(BranchInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &BRANCH_INSTRUCTION_KIND);
rt::forward!(CallBuiltinInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_BUILTIN_INSTRUCTION_KIND);
rt::forward!(CallBuiltinPointerInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_BUILTIN_POINTER_INSTRUCTION_KIND);
rt::forward!(CallCsaMacroAndBranchInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_CSA_MACRO_AND_BRANCH_INSTRUCTION_KIND);
rt::forward!(CallCsaMacroInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_CSA_MACRO_INSTRUCTION_KIND);
rt::forward!(CallIntrinsicInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_INTRINSIC_INSTRUCTION_KIND);
rt::forward!(CallRuntimeInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CALL_RUNTIME_INSTRUCTION_KIND);
rt::forward!(ConstexprBranchInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &CONSTEXPR_BRANCH_INSTRUCTION_KIND);
rt::forward!(DeleteRangeInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &DELETE_RANGE_INSTRUCTION_KIND);
rt::forward!(GotoExternalInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &GOTO_EXTERNAL_INSTRUCTION_KIND);
rt::forward!(GotoInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &GOTO_INSTRUCTION_KIND);
rt::forward!(LoadBitFieldInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &LOAD_BIT_FIELD_INSTRUCTION_KIND);
rt::forward!(LoadReferenceInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &LOAD_REFERENCE_INSTRUCTION_KIND);
rt::forward!(MakeLazyNodeInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &MAKE_LAZY_NODE_INSTRUCTION_KIND);
rt::forward!(NamespaceConstantInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &NAMESPACE_CONSTANT_INSTRUCTION_KIND);
rt::forward!(PeekInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &PEEK_INSTRUCTION_KIND);
rt::forward!(PokeInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &POKE_INSTRUCTION_KIND);
rt::forward!(PrintErrorInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &PRINT_ERROR_INSTRUCTION_KIND);
rt::forward!(PushBuiltinPointerInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &PUSH_BUILTIN_POINTER_INSTRUCTION_KIND);
rt::forward!(PushUninitializedInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &PUSH_UNINITIALIZED_INSTRUCTION_KIND);
rt::forward!(ReturnInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &RETURN_INSTRUCTION_KIND);
rt::forward!(StoreBitFieldInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &STORE_BIT_FIELD_INSTRUCTION_KIND);
rt::forward!(StoreReferenceInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &STORE_REFERENCE_INSTRUCTION_KIND);
rt::forward!(UnsafeCastInstruction as Kind: value() -> &'static rt::Const<InstructionKind> = &UNSAFE_CAST_INSTRUCTION_KIND);

pub unsafe fn expect_type(expected: Ptr<Type>, actual: Ptr<Type>) {
    if expected != actual {
        {
            report_error_type::<15, _, 12>(
                Ptr::new(rt::literal(b"expected type \0")),
                expected,
                Ptr::new(rt::literal(b" but found \0")),
                actual,
            );
            return rt::nothing();
        };
    }
}

pub unsafe fn expect_subtype(subtype: Ptr<Type>, supertype: Ptr<Type>) {
    if !subtype.dyn_is_subtype_of(supertype) {
        {
            report_error_type::<6, _, 22>(
                Ptr::new(rt::literal(b"type \0")),
                subtype,
                Ptr::new(rt::literal(b" is not a subtype of \0")),
                supertype,
            );
            return rt::nothing();
        };
    }
}

impl PeekInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let mut type_ = *stack.peek(self.slot);
        if self.widened_type.to_bool() {
            if type_.is_top_type() {
                let top_type: Ptr<TopType> = TopType::cast(type_.cast());
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    {
                        report_error_with_arg::<string, string>({
                            add_str_copy(t_2.p(), c"use of ".p(), {
                                top_type.reason(t.p());
                                t.live()
                            });
                            t_2.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(expect_subtype(type_, *self.widened_type.deref()));
            type_ = *self.widened_type.deref();
        }
        stack.push(type_);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.push(*locations.peek(self.slot));
    }
}

impl PokeInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let mut type_ = *stack.top();
        if self.widened_type.to_bool() {
            rt::ok!(expect_subtype(type_, *self.widened_type.deref()));
            type_ = *self.widened_type.deref();
        }
        stack.poke(self.slot, type_);
        stack.pop();
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.poke(self.slot, locations.pop());
    }
}

impl DeleteRangeInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        stack.delete_range(self.range);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.delete_range(self.range);
    }
}

impl PushUninitializedInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        stack.push(self.type_);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl PushBuiltinPointerInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        stack.push(self.type_);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl NamespaceConstantInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        {
            rt::temp!(t, TypeVector);
            stack.push_many({
                rt::ok!(lower_type(t.p(), self.constant.type_()));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        let mut i: usize = 0;
        while i < rt::ok!(self.get_value_definition_count()) {
            locations.push(self.get_value_definition(i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_type(t.p(), self.constant.type_()));
            t.live()
        })
        .size()
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }
}

pub unsafe fn print_namespace_constant_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<NamespaceConstantInstruction>,
) -> Ptr<ostream> {
    print_string(print_str(os, c"NamespaceConstant ".p()), instruction.constant.external_name())
}

rt::forward!(Ptr<ostream> as OpShl<NamespaceConstantInstruction>: op_shl(os: Self, instruction: Ptr<NamespaceConstantInstruction>) -> Self = print_namespace_constant_instruction);

impl InstructionBase {
    pub unsafe fn invalidate_transient_types(&self, stack: Ptr<Stack<Ptr<Type>>>) {
        let mut current: Ptr<Ptr<Type>> = stack.begin_mut();
        while current != stack.end_mut() {
            if (*current).dyn_is_transient() {
                rt::local!(stream, stringstream);
                stream.construct();
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t, string);
                    print_string(
                        print_str(
                            rt::ok!(print_type(
                                print_str(
                                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"type ".p()
                                ),
                                *current
                            )),
                            c" is made invalid by transitioning callable invocation at ".p(),
                        ),
                        {
                            position_as_string(t.p(), self.pos);
                            t.live()
                        },
                    );
                }
                {
                    rt::temp!(t, string);
                    *current.m() = TypeOracle::get_top_type(
                        {
                            stream.str(t.p());
                            t.live()
                        },
                        *current,
                    )
                    .cast();
                }
            }
            current = current.add(1);
        }
    }
}

impl CallIntrinsicInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            self.intrinsic.signature().parameter_types.p(),
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = parameter_types.size().wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: Ptr<Type> = stack.pop();
            let parameter_type = *parameter_types.back_mut();
            parameter_types.pop_back();
            if arg_type != parameter_type {
                {
                    report_error_2::<Ptr<Type>, 11, _, 17, _, 17, _>(
                        Ptr::new(rt::literal(b"parameter \0")),
                        i.p(),
                        Ptr::new(rt::literal(b": expected type \0")),
                        parameter_type,
                        Ptr::new(rt::literal(b" but found type \0")),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if self.intrinsic.is_transitioning() {
            rt::ok!(self.invalidate_transient_types(stack));
        }
        {
            rt::temp!(t, TypeVector);
            stack.push_many({
                rt::ok!(lower_type(t.p(), self.intrinsic.signature().return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(
            parameter_types,
            self.intrinsic.signature().parameter_types.p(),
            0
        ));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), parameter_types.size());
            t.live();
        }
        let mut i: usize = 0;
        while i < rt::ok!(self.get_value_definition_count()) {
            locations.push(DefinitionLocation::instruction(self.p().cast(), i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_type(t.p(), self.intrinsic.signature().return_type));
            t.live()
        })
        .size()
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }
}

pub unsafe fn print_call_intrinsic_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallIntrinsicInstruction>,
) -> Ptr<ostream> {
    print_string(print_str(os, c"CallIntrinsic ".p()), instruction.intrinsic.readable_name());
    if !instruction.specialization_types.empty() {
        print_str(os, c"<".p());
        rt::ok!(print_comma_separated_list_with_transform_type_vector::<Ptr<PrintCallIntrinsicInstructionClosure>>(
            os,
            instruction.specialization_types.p(),
            Ptr::to(&mut PrintCallIntrinsicInstructionClosure { _empty: 0 })
        ));
        print_str(os, c">".p());
    }
    print_str(os, c"(".p());
    print_comma_separated_list_string(os, instruction.constexpr_arguments.p());
    print_str(os, c")".p());
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<CallIntrinsicInstruction>: op_shl(os: Self, instruction: Ptr<CallIntrinsicInstruction>) -> Self = print_call_intrinsic_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintCallIntrinsicInstructionClosure {
    pub _empty: u8,
}

impl PrintCallIntrinsicInstructionClosure {
    #[inline]
    pub unsafe fn call(&self, type_: Ptr<Type>) -> Ptr<Type> { type_ }
}

impl CallCsaMacroInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = parameter_types.size().wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: Ptr<Type> = stack.pop();
            let parameter_type = *parameter_types.back_mut();
            parameter_types.pop_back();
            if arg_type != parameter_type {
                {
                    report_error_2::<Ptr<Type>, 11, _, 17, _, 17, _>(
                        Ptr::new(rt::literal(b"parameter \0")),
                        i.p(),
                        Ptr::new(rt::literal(b": expected type \0")),
                        parameter_type,
                        Ptr::new(rt::literal(b" but found type \0")),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if self.macro_.is_transitioning() {
            rt::ok!(self.invalidate_transient_types(stack));
        }
        if self.catch_block.to_bool() {
            rt::scoped!(Stack<Ptr<Type>>, catch_stack = Stack::new_copy(stack));
            catch_stack.push(rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!((*self.catch_block.deref()).set_input_types(catch_stack.p()));
        }
        {
            rt::temp!(t, TypeVector);
            stack.push_many({
                rt::ok!(lower_type(t.p(), self.macro_.signature().return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), parameter_types.size());
            t.live();
        }
        if self.catch_block.to_bool() {
            locations.push(*(*Ptr::to(&mut rt::ok!(self.get_exception_object_definition()))).deref_move());
            (*self.catch_block.deref()).merge_input_definitions(locations, worklist);
            locations.pop();
        }
        let mut i: usize = 0;
        while i < rt::ok!(self.get_value_definition_count()) {
            locations.push(self.get_value_definition(i));
            i += 1;
        }
    }

    pub unsafe fn get_exception_object_definition(&self) -> optional_3<DefinitionLocation> {
        if !self.catch_block.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut DefinitionLocation::instruction(
            self.p().cast(),
            rt::ok!(self.get_value_definition_count()),
        )))
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_type(t.p(), self.macro_.signature().return_type));
            t.live()
        })
        .size()
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }
}

pub unsafe fn print_call_csa_macro_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallCsaMacroInstruction>,
) -> Ptr<ostream> {
    print_string(print_str(os, c"CallCsaMacro ".p()), instruction.macro_.readable_name());
    print_str(os, c"(".p());
    print_comma_separated_list_string(os, instruction.constexpr_arguments.p());
    print_str(os, c")".p());
    if instruction.catch_block.to_bool() {
        print_str(os, c", catch block ".p()).shl_usize((*instruction.catch_block.deref()).id());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<CallCsaMacroInstruction>: op_shl(os: Self, instruction: Ptr<CallCsaMacroInstruction>) -> Self = print_call_csa_macro_instruction);

impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = parameter_types.size().wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: Ptr<Type> = stack.pop();
            let parameter_type = *parameter_types.back_mut();
            parameter_types.pop_back();
            if arg_type != parameter_type {
                {
                    report_error_2::<Ptr<Type>, 11, _, 17, _, 17, _>(
                        Ptr::new(rt::literal(b"parameter \0")),
                        i.p(),
                        Ptr::new(rt::literal(b": expected type \0")),
                        parameter_type,
                        Ptr::new(rt::literal(b" but found type \0")),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if self.label_blocks.size() != self.macro_.signature().labels.size() {
            {
                report_error_with_arg::<Ptr<[i8; 23]>, [i8; 23]>(Ptr::new(rt::literal(b"wrong number of labels\0")));
                return rt::nothing();
            };
        }
        let mut i: usize = 0;
        while i < self.label_blocks.size() {
            {
                rt::scoped!(Stack<Ptr<Type>>, continuation_stack = Stack::new_copy(stack));
                {
                    rt::temp!(t, TypeVector);
                    continuation_stack.push_many({
                        rt::ok!(lower_parameter_types(t.p(), self.macro_.signature().labels.index(i).types.p()));
                        t.live()
                    });
                }
                rt::ok!((*self.label_blocks.index(i)).set_input_types(continuation_stack.p()));
            }
            i += 1;
        }
        if self.macro_.is_transitioning() {
            rt::ok!(self.invalidate_transient_types(stack));
        }
        if self.catch_block.to_bool() {
            rt::scoped!(Stack<Ptr<Type>>, catch_stack = Stack::new_copy(stack));
            catch_stack.push(rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!((*self.catch_block.deref()).set_input_types(catch_stack.p()));
        }
        if self.macro_.signature().return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::scoped!(Stack<Ptr<Type>>, return_stack = Stack::new_copy(stack));
            {
                rt::temp!(t, TypeVector);
                return_stack.push_many({
                    rt::ok!(lower_type(t.p(), self.macro_.signature().return_type));
                    t.live()
                });
            }
            if eq_value(self.return_continuation, NULLOPT) {
                {
                    report_error_with_arg::<Ptr<[i8; 29]>, [i8; 29]>(Ptr::new(rt::literal(
                        b"missing return continuation.\0",
                    )));
                    return rt::nothing();
                };
            }
            rt::ok!((*self.return_continuation.deref()).set_input_types(return_stack.p()));
        } else if !eq_value(self.return_continuation, NULLOPT) {
            {
                report_error_with_arg::<Ptr<[i8; 33]>, [i8; 33]>(Ptr::new(rt::literal(
                    b"unreachable return continuation.\0",
                )));
                return rt::nothing();
            };
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), parameter_types.size());
            t.live();
        }
        let mut label_index: usize = 0;
        while label_index < self.label_blocks.size() {
            let count: usize = rt::ok!(self.get_label_value_definition_count(label_index));
            for i in 0..count {
                locations.push(rt::ok!(self.get_label_value_definition(label_index, i)));
            }
            (*self.label_blocks.index(label_index)).merge_input_definitions(locations, worklist);
            {
                rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
                locations.pop_many(t.p(), count);
                t.live();
            }
            label_index += 1;
        }
        if self.catch_block.to_bool() {
            locations.push(*(*Ptr::to(&mut rt::ok!(self.get_exception_object_definition()))).deref_move());
            (*self.catch_block.deref()).merge_input_definitions(locations, worklist);
            locations.pop();
        }
        if self.macro_.signature().return_type != rt::ok!(TypeOracle::get_never_type()) {
            if self.return_continuation.to_bool() {
                let count: usize = rt::ok!(self.get_value_definition_count());
                for i in 0..count {
                    locations.push(self.get_value_definition(i));
                }
                (*self.return_continuation.deref()).merge_input_definitions(locations, worklist);
                {
                    rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
                    locations.pop_many(t.p(), count);
                    t.live();
                }
            }
        }
    }

    pub unsafe fn get_label_count(&self) -> usize { self.label_blocks.size() }

    pub unsafe fn get_label_value_definition_count(&self, label: usize) -> usize {
        rt::dcheck!(label < self.get_label_count());
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_parameter_types(t.p(), self.macro_.signature().labels.index(label).types.p()));
            t.live()
        })
        .size()
    }

    pub unsafe fn get_label_value_definition(&self, label: usize, index: usize) -> DefinitionLocation {
        rt::dcheck!(index < self.get_label_value_definition_count(label));
        let mut offset: usize = rt::ok!(self.get_value_definition_count())
            .wrapping_add(if self.catch_block.to_bool() { 1i32 } else { 0i32 } as usize);
        for label_index in 0..label {
            offset = offset.wrapping_add(rt::ok!(self.get_label_value_definition_count(label_index)));
        }
        DefinitionLocation::instruction(self.p().cast(), offset.wrapping_add(index))
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        if self.macro_.signature().return_type == rt::ok!(TypeOracle::get_never_type()) {
            return 0;
        }
        if !self.return_continuation.to_bool() {
            return 0;
        }
        {
            rt::temp!(t, TypeVector);
            ({
                rt::ok!(lower_type(t.p(), self.macro_.signature().return_type));
                t.live()
            })
            .size()
        }
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }

    pub unsafe fn get_exception_object_definition(&self) -> optional_3<DefinitionLocation> {
        if !self.catch_block.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut DefinitionLocation::instruction(
            self.p().cast(),
            rt::ok!(self.get_value_definition_count()),
        )))
    }
}

pub unsafe fn print_call_csa_macro_and_branch_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallCsaMacroAndBranchInstruction>,
) -> Ptr<ostream> {
    print_string(print_str(os, c"CallCsaMacroAndBranch ".p()), instruction.macro_.readable_name());
    print_str(os, c"(".p());
    print_comma_separated_list_string(os, instruction.constexpr_arguments.p());
    print_str(os, c")".p());
    if instruction.return_continuation.to_bool() {
        print_str(os, c", return continuation ".p()).shl_usize((*instruction.return_continuation.deref()).id());
    }
    if !instruction.label_blocks.empty() {
        print_str(os, c", label blocks ".p());
        print_comma_separated_list_with_transform(
            os,
            instruction.label_blocks.p(),
            Ptr::to(&mut PrintCallCsaMacroAndBranchInstructionClosure { _empty: 0 }),
        );
    }
    if instruction.catch_block.to_bool() {
        print_str(os, c", catch block ".p()).shl_usize((*instruction.catch_block.deref()).id());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<CallCsaMacroAndBranchInstruction>: op_shl(os: Self, instruction: Ptr<CallCsaMacroAndBranchInstruction>) -> Self = print_call_csa_macro_and_branch_instruction);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintCallCsaMacroAndBranchInstructionClosure {
    pub _empty: u8,
}

impl PrintCallCsaMacroAndBranchInstructionClosure {
    #[inline]
    pub unsafe fn call(&self, block: Ptr<Block>) -> usize { block.id() }
}

impl CallBuiltinInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let mut argument_types = rt::room!(TypeVector);
        stack.pop_many_type(argument_types.p(), self.argc);
        let _argument_types = rt::guard(argument_types.p());
        if {
            rt::temp!(t, TypeVector);
            !eq(argument_types.p(), {
                rt::ok!(lower_parameter_types_parameter_types(t.p(), self.builtin.signature().parameter_types.p(), 0));
                t.live()
            })
        } {
            {
                report_error_with_arg::<Ptr<[i8; 21]>, [i8; 21]>(Ptr::new(rt::literal(b"wrong argument types\0")));
                return rt::nothing();
            };
        }
        if self.builtin.is_transitioning() {
            rt::ok!(self.invalidate_transient_types(stack));
        }
        if self.catch_block.to_bool() {
            rt::scoped!(Stack<Ptr<Type>>, catch_stack = Stack::new_copy(stack));
            catch_stack.push(rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!((*self.catch_block.deref()).set_input_types(catch_stack.p()));
        }
        {
            rt::temp!(t, TypeVector);
            stack.push_many({
                rt::ok!(lower_type(t.p(), self.builtin.signature().return_type));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), self.argc);
            t.live();
        }
        if self.catch_block.to_bool() {
            locations.push(*(*Ptr::to(&mut rt::ok!(self.get_exception_object_definition()))).deref_move());
            (*self.catch_block.deref()).merge_input_definitions(locations, worklist);
            locations.pop();
        }
        let mut i: usize = 0;
        while i < rt::ok!(self.get_value_definition_count()) {
            locations.push(self.get_value_definition(i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_type(t.p(), self.builtin.signature().return_type));
            t.live()
        })
        .size()
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }

    pub unsafe fn get_exception_object_definition(&self) -> optional_3<DefinitionLocation> {
        if !self.catch_block.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut DefinitionLocation::instruction(
            self.p().cast(),
            rt::ok!(self.get_value_definition_count()),
        )))
    }
}

impl CallBuiltinPointerInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let mut argument_types = rt::room!(TypeVector);
        stack.pop_many_type(argument_types.p(), self.argc);
        let _argument_types = rt::guard(argument_types.p());
        let f: Ptr<BuiltinPointerType> = BuiltinPointerType::dynamic_cast(stack.pop().cast());
        if f.is_null() {
            {
                report_error_with_arg::<Ptr<[i8; 31]>, [i8; 31]>(Ptr::new(rt::literal(
                    b"expected function pointer type\0",
                )));
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t, TypeVector);
            !eq(argument_types.p(), {
                rt::ok!(lower_parameter_types(t.p(), f.parameter_types()));
                t.live()
            })
        } {
            {
                report_error_with_arg::<Ptr<[i8; 21]>, [i8; 21]>(Ptr::new(rt::literal(b"wrong argument types\0")));
                return rt::nothing();
            };
        }
        rt::dcheck!(self.type_ == f);
        // TODO(turbofan): Only invalidate transient types if the function pointer
        // type is transitioning.
        rt::ok!(self.invalidate_transient_types(stack));
        {
            rt::temp!(t, TypeVector);
            stack.push_many({
                rt::ok!(lower_type(t.p(), f.return_type()));
                t.live()
            });
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), self.argc.wrapping_add(1));
            t.live();
        }
        let mut i: usize = 0;
        while i < rt::ok!(self.get_value_definition_count()) {
            locations.push(self.get_value_definition(i));
            i += 1;
        }
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        rt::temp!(t, TypeVector);
        ({
            rt::ok!(lower_type(t.p(), self.type_.return_type()));
            t.live()
        })
        .size()
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }
}

pub unsafe fn print_call_builtin_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallBuiltinInstruction>,
) -> Ptr<ostream> {
    print_str(print_string(print_str(os, c"CallBuiltin ".p()), instruction.builtin.readable_name()), c", argc: ".p())
        .shl_usize(instruction.argc);
    if instruction.is_tailcall {
        print_str(os, c", is_tailcall".p());
    }
    if instruction.catch_block.to_bool() {
        print_str(os, c", catch block ".p()).shl_usize((*instruction.catch_block.deref()).id());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<CallBuiltinInstruction>: op_shl(os: Self, instruction: Ptr<CallBuiltinInstruction>) -> Self = print_call_builtin_instruction);

impl CallRuntimeInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let mut argument_types = rt::room!(TypeVector);
        stack.pop_many_type(argument_types.p(), self.argc);
        let _argument_types = rt::guard(argument_types.p());
        if {
            rt::temp!(t, TypeVector);
            !eq(argument_types.p(), {
                rt::ok!(lower_parameter_types_parameter_types(
                    t.p(),
                    self.runtime_function.signature().parameter_types.p(),
                    self.argc
                ));
                t.live()
            })
        } {
            {
                report_error_with_arg::<Ptr<[i8; 21]>, [i8; 21]>(Ptr::new(rt::literal(b"wrong argument types\0")));
                return rt::nothing();
            };
        }
        if self.runtime_function.is_transitioning() {
            rt::ok!(self.invalidate_transient_types(stack));
        }
        if self.catch_block.to_bool() {
            rt::scoped!(Stack<Ptr<Type>>, catch_stack = Stack::new_copy(stack));
            catch_stack.push(rt::ok!(TypeOracle::get_js_any_type()));
            rt::ok!((*self.catch_block.deref()).set_input_types(catch_stack.p()));
        }
        let return_type = self.runtime_function.signature().return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            {
                rt::temp!(t, TypeVector);
                stack.push_many({
                    rt::ok!(lower_type(t.p(), return_type));
                    t.live()
                });
            }
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), self.argc);
            t.live();
        }
        if self.catch_block.to_bool() {
            locations.push(*(*Ptr::to(&mut rt::ok!(self.get_exception_object_definition()))).deref_move());
            (*self.catch_block.deref()).merge_input_definitions(locations, worklist);
            locations.pop();
        }
        let return_type = self.runtime_function.signature().return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            let mut i: usize = 0;
            while i < rt::ok!(self.get_value_definition_count()) {
                locations.push(self.get_value_definition(i));
                i += 1;
            }
        }
    }

    pub unsafe fn get_value_definition_count(&self) -> usize {
        let return_type = self.runtime_function.signature().return_type;
        if return_type == rt::ok!(TypeOracle::get_never_type()) {
            return 0;
        }
        {
            rt::temp!(t, TypeVector);
            ({
                rt::ok!(lower_type(t.p(), return_type));
                t.live()
            })
            .size()
        }
    }

    // DCHECK_LT(index, get_value_definition_count());
    pub unsafe fn get_value_definition(&self, index: usize) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), index)
    }

    pub unsafe fn get_exception_object_definition(&self) -> optional_3<DefinitionLocation> {
        if !self.catch_block.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut DefinitionLocation::instruction(
            self.p().cast(),
            rt::ok!(self.get_value_definition_count()),
        )))
    }
}

pub unsafe fn print_call_runtime_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<CallRuntimeInstruction>,
) -> Ptr<ostream> {
    print_str(
        print_string(print_str(os, c"CallRuntime ".p()), instruction.runtime_function.readable_name()),
        c", argc: ".p(),
    )
    .shl_usize(instruction.argc);
    if instruction.is_tailcall {
        print_str(os, c", is_tailcall".p());
    }
    if instruction.catch_block.to_bool() {
        print_str(os, c", catch block ".p()).shl_usize((*instruction.catch_block.deref()).id());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<CallRuntimeInstruction>: op_shl(os: Self, instruction: Ptr<CallRuntimeInstruction>) -> Self = print_call_runtime_instruction);

impl BranchInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        let condition_type: Ptr<Type> = stack.pop();
        if condition_type != rt::ok!(TypeOracle::get_bool_type()) {
            {
                report_error_with_arg::<Ptr<[i8; 32]>, [i8; 32]>(Ptr::new(rt::literal(
                    b"condition has to have type bool\0",
                )));
                return rt::nothing();
            };
        }
        rt::ok!(self.if_true.set_input_types(stack));
        rt::ok!(self.if_false.set_input_types(stack));
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.pop();
        self.if_true.merge_input_definitions(locations, worklist);
        self.if_false.merge_input_definitions(locations, worklist);
    }
}

pub unsafe fn print_branch_instruction(os: Ptr<ostream>, instruction: Ptr<BranchInstruction>) -> Ptr<ostream> {
    print_str(print_str(os, c"Branch true: ".p()).shl_usize(instruction.if_true.id()), c", false: ".p())
        .shl_usize(instruction.if_false.id())
}

rt::forward!(Ptr<ostream> as OpShl<BranchInstruction>: op_shl(os: Self, instruction: Ptr<BranchInstruction>) -> Self = print_branch_instruction);

impl ConstexprBranchInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(self.if_true.set_input_types(stack));
        rt::ok!(self.if_false.set_input_types(stack));
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        self.if_true.merge_input_definitions(locations, worklist);
        self.if_false.merge_input_definitions(locations, worklist);
    }
}

pub unsafe fn print_constexpr_branch_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<ConstexprBranchInstruction>,
) -> Ptr<ostream> {
    print_str(
        print_str(print_string(print_str(os, c"ConstexprBranch ".p()), instruction.condition.p()), c", true: ".p())
            .shl_usize(instruction.if_true.id()),
        c", false: ".p(),
    )
    .shl_usize(instruction.if_false.id())
}

rt::forward!(Ptr<ostream> as OpShl<ConstexprBranchInstruction>: op_shl(os: Self, instruction: Ptr<ConstexprBranchInstruction>) -> Self = print_constexpr_branch_instruction);

impl GotoInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(self.destination.set_input_types(stack));
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        self.destination.merge_input_definitions(locations, worklist);
    }
}

pub unsafe fn print_goto_instruction(os: Ptr<ostream>, instruction: Ptr<GotoInstruction>) -> Ptr<ostream> {
    print_str(os, c"Goto ".p()).shl_usize(instruction.destination.id())
}

rt::forward!(Ptr<ostream> as OpShl<GotoInstruction>: op_shl(os: Self, instruction: Ptr<GotoInstruction>) -> Self = print_goto_instruction);

impl GotoExternalInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        if self.variable_names.size() != stack.size() {
            {
                report_error_with_arg::<Ptr<[i8; 48]>, [i8; 48]>(Ptr::new(rt::literal(
                    b"goto external label with wrong parameter count.\0",
                )));
                return rt::nothing();
            };
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
    }
}

impl ReturnInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        {
            rt::temp!(t, TypeVector);
            rt::ok!(cfg.set_return_type({
                stack.pop_many_type(t.p(), self.count);
                t.live()
            }));
        }
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), self.count);
            t.live();
        }
    }
}

impl PrintErrorInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {}

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
    }
}

impl AbortInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {}

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
    }
}

impl UnsafeCastInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        stack.poke(stack.above_top().sub(1), self.destination_type);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.poke(locations.above_top().sub(1), self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl LoadReferenceInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(expect_type(rt::ok!(TypeOracle::get_int_ptr_type()), stack.pop()));
        rt::ok!(expect_subtype(
            stack.pop(),
            rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(TypeOracle::get_heap_object_type()),
                rt::ok!(TypeOracle::get_tagged_zero_pattern_type())
            ))
        ));
        // DCHECK_EQ(std::vector<const Type*>{type}, lower_type(type));
        stack.push(self.type_);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.pop();
        locations.pop();
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl StoreReferenceInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(expect_subtype(stack.pop(), self.type_));
        rt::ok!(expect_type(rt::ok!(TypeOracle::get_int_ptr_type()), stack.pop()));
        rt::ok!(expect_subtype(
            stack.pop(),
            rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(TypeOracle::get_heap_object_type()),
                rt::ok!(TypeOracle::get_tagged_zero_pattern_type())
            ))
        ));
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.pop();
        locations.pop();
        locations.pop();
    }
}

impl LoadBitFieldInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(expect_type(self.bit_field_struct_type, stack.pop()));
        stack.push(self.bit_field.name_and_type.type_);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.pop();
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl StoreBitFieldInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::ok!(expect_subtype(self.bit_field.name_and_type.type_, stack.pop()));
        rt::ok!(expect_type(self.bit_field_struct_type, stack.pop()));
        stack.push(self.bit_field_struct_type);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        locations.pop();
        locations.pop();
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

impl MakeLazyNodeInstruction {
    pub unsafe fn type_instruction(&self, stack: Ptr<Stack<Ptr<Type>>>, cfg: Ptr<ControlFlowGraph>) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        let mut i = parameter_types.size().wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type: Ptr<Type> = stack.pop();
            let parameter_type = *parameter_types.back_mut();
            parameter_types.pop_back();
            if arg_type != parameter_type {
                {
                    report_error_2::<Ptr<Type>, 11, _, 17, _, 17, _>(
                        Ptr::new(rt::literal(b"parameter \0")),
                        i.p(),
                        Ptr::new(rt::literal(b": expected type \0")),
                        parameter_type,
                        Ptr::new(rt::literal(b" but found type \0")),
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        stack.push(self.result_type);
    }

    pub unsafe fn recompute_definition_locations(
        &self,
        locations: Ptr<Stack<DefinitionLocation>>,
        worklist: Ptr<Worklist>,
    ) {
        rt::local!(parameter_types, TypeVector);
        rt::ok!(lower_parameter_types_parameter_types(parameter_types, self.macro_.signature().parameter_types.p(), 0));
        let _parameter_types = rt::guard(parameter_types);
        {
            rt::temp!(t, vector<DefinitionLocation, allocator<DefinitionLocation>>);
            locations.pop_many(t.p(), parameter_types.size());
            t.live();
        }
        locations.push(self.get_value_definition());
    }

    pub unsafe fn get_value_definition(&self) -> DefinitionLocation {
        DefinitionLocation::instruction(self.p().cast(), 0)
    }
}

pub unsafe fn print_make_lazy_node_instruction(
    os: Ptr<ostream>,
    instruction: Ptr<MakeLazyNodeInstruction>,
) -> Ptr<ostream> {
    rt::ok!(print_type(
        print_str(print_string(print_str(os, c"MakeLazyNode ".p()), instruction.macro_.readable_name()), c", ".p()),
        instruction.result_type
    ));
    for arg in rt::each(instruction.constexpr_arguments.begin().__i, instruction.constexpr_arguments.end().__i) {
        print_string(print_str(os, c", ".p()), arg);
    }
    os
}

rt::forward!(Ptr<ostream> as OpShlMakeLazyNodeInstruction<MakeLazyNodeInstruction>: op_shl(os: Self, instruction: Ptr<MakeLazyNodeInstruction>) -> Self = print_make_lazy_node_instruction);

impl CallRuntimeInstruction {
    pub unsafe fn is_block_terminator(&self) -> bool {
        self.is_tailcall || self.runtime_function.signature().return_type == rt::ok!(TypeOracle::get_never_type())
    }
}
