// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instructions.cc, src/torque/instructions.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::FieldSynchronization;
use crate::src::torque::copies::lib::__memory::unique_ptr::unique_ptr_InstructionBase;
use crate::src::torque::copies::lib::__optional::comparison::op_eq_Block_ptr;
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_DefinitionLocation, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{
    LabelDeclarationVector, vector_Block_ptr, vector_DefinitionLocation, vector_const_Type_ptr,
};
use crate::src::torque::copies::src::base::contextual::ContextualVariable_e4cb;
use crate::src::torque::declarable::{Builtin, Callable, Intrinsic, Macro, NamespaceConstant, RuntimeFunction, Value};
use crate::src::torque::source_positions::{PositionAsString, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    BitField, BuiltinPointerType, LowerParameterTypes, LowerParameterTypes_ParameterTypes_ref, LowerType, TopType,
    Type, TypeBase, Type_vtable,
};
use crate::src::torque::utils::{
    BottomOffset, PrintCommaSeparatedList_Lambda_vector_Block_ptr,
    PrintCommaSeparatedList_Lambda_vector_const_Type_ptr, PrintCommaSeparatedList_vector_string,
    ReportError_i8_array_ref_8e42, ReportError_i8_array_ref_b4cb, ReportError_i8_array_ref_c6b9, ReportError_string,
    StackRange, Stack_DefinitionLocation, Stack_const_Type_ptr, StringLiteralQuote, Worklist_Block_ptr,
    op_shl_BottomOffset, torque_ReportError_i8_array_ref_i8_array_ref_95_44917,
    torque_ReportError_i8_array_ref_i8_array_ref_95_4f984, torque_ReportError_i8_array_ref_i8_array_ref_95_57db1,
    torque_ReportError_i8_array_ref_i8_array_ref_95_800bb, torque_ReportError_i8_array_ref_i8_array_ref_95_99680,
    torque_ReportError_i8_array_ref_i8_array_ref_95_9e329, torque_ReportError_i8_array_ref_i8_array_ref_95_feafb,
};

impl AbortInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_AbortInstruction_ref_f98d9(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static AbortInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kAbortInstruction);

impl BranchInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_BranchInstruction_ref_bc9bd(this),
        ) as *mut InstructionBase)
    }
}

pub static BranchInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kBranchInstruction);

impl CallBuiltinInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_CallBuiltinInstruction_ref_09605(this),
        ) as *mut InstructionBase)
    }
}

pub static CallBuiltinInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallBuiltinInstruction);

impl CallBuiltinPointerInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_CallBuiltinPointerInstruction_ref_9f4fc(this),
        ) as *mut InstructionBase)
    }
}

pub static CallBuiltinPointerInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallBuiltinPointerInstruction);

impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static CallCsaMacroAndBranchInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallCsaMacroAndBranchInstruction);

impl CallCsaMacroInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static CallCsaMacroInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallCsaMacroInstruction);

impl CallIntrinsicInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static CallIntrinsicInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallIntrinsicInstruction);

impl CallRuntimeInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_CallRuntimeInstruction_ref_c923d(this),
        ) as *mut InstructionBase)
    }
}

pub static CallRuntimeInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kCallRuntimeInstruction);

impl ConstexprBranchInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_ConstexprBranchInstruction_ref_030f9(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static ConstexprBranchInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kConstexprBranchInstruction);

impl DeleteRangeInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_DeleteRangeInstruction_ref_81a6c(this),
        ) as *mut InstructionBase)
    }
}

pub static DeleteRangeInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kDeleteRangeInstruction);

impl GotoExternalInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_GotoExternalInstruction_ref_54fbe(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static GotoExternalInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kGotoExternalInstruction);

impl GotoInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_GotoInstruction_ref_c9620(this),
        ) as *mut InstructionBase)
    }
}

pub static GotoInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kGotoInstruction);

impl LoadBitFieldInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_LoadBitFieldInstruction_ref_6979b(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static LoadBitFieldInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kLoadBitFieldInstruction);

impl LoadReferenceInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_LoadReferenceInstruction_ref_dc726(this),
        ) as *mut InstructionBase)
    }
}

pub static LoadReferenceInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kLoadReferenceInstruction);

impl MakeLazyNodeInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static MakeLazyNodeInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kMakeLazyNodeInstruction);

impl NamespaceConstantInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_NamespaceConstantInstruction_ref_192af(this),
        ) as *mut InstructionBase)
    }
}

pub static NamespaceConstantInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kNamespaceConstantInstruction);

impl PeekInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_PeekInstruction_ref_16079(this),
        ) as *mut InstructionBase)
    }
}

pub static PeekInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kPeekInstruction);

impl PokeInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_PokeInstruction_ref_7c58b(this),
        ) as *mut InstructionBase)
    }
}

pub static PokeInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kPokeInstruction);

impl PrintErrorInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_PrintErrorInstruction_ref_adccc(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static PrintErrorInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kPrintErrorInstruction);

impl PushBuiltinPointerInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_PushBuiltinPointerInstruction_ref_373d5(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static PushBuiltinPointerInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kPushBuiltinPointerInstruction);

impl PushUninitializedInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_PushUninitializedInstruction_ref_b6477(this),
        ) as *mut InstructionBase)
    }
}

pub static PushUninitializedInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kPushUninitializedInstruction);

impl ReturnInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_ReturnInstruction_ref_53b89(this),
        ) as *mut InstructionBase)
    }
}

pub static ReturnInstruction_kKind: rt::Const<InstructionKind> = rt::Const::new(instruction_kind::kReturnInstruction);

impl StoreBitFieldInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::torque_ctor_StoreBitFieldInstruction_ref_d5135(p_1, this);
            p_1
        } as *mut InstructionBase)
    }
}

pub static StoreBitFieldInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kStoreBitFieldInstruction);

impl StoreReferenceInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_StoreReferenceInstruction_ref_e2c5a(this),
        ) as *mut InstructionBase)
    }
}

pub static StoreReferenceInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kStoreReferenceInstruction);

impl UnsafeCastInstruction {
    pub unsafe fn Assign(this: *mut Self, other: *const InstructionBase) {
        Self::op_assign(this, other as *const Self);
    }

    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_InstructionBase {
        unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::torque_new_UnsafeCastInstruction_ref_15e1e(this),
        ) as *mut InstructionBase)
    }
}

pub static UnsafeCastInstruction_kKind: rt::Const<InstructionKind> =
    rt::Const::new(instruction_kind::kUnsafeCastInstruction);

pub unsafe fn ExpectType(expected: *const Type, actual: *const Type) {
    if expected != actual {
        {
            ReportError_i8_array_ref_8e42(
                c"expected type ".as_ptr() as *const [i8; 15],
                expected,
                c" but found ".as_ptr() as *const [i8; 12],
                actual,
            );
            return rt::nothing();
        };
    }
}

pub unsafe fn ExpectSubtype(subtype: *const Type, supertype: *const Type) {
    if !((**(subtype as *const *const Type_vtable)).IsSubtypeOf)(subtype, supertype) {
        {
            ReportError_i8_array_ref_b4cb(
                c"type ".as_ptr() as *const [i8; 6],
                subtype,
                c" is not a subtype of ".as_ptr() as *const [i8; 22],
                supertype,
            );
            return rt::nothing();
        };
    }
}

impl PeekInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut type_ = *Stack_const_Type_ptr::Peek(stack, (*this).slot);
        if (*this).widened_type.to_bool() {
            if TypeBase::IsTopType(type_ as *const TypeBase) {
                let top_type = TopType::cast(type_ as *const TypeBase);
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    {
                        ReportError_string({
                            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"use of ".as_ptr(), {
                                TopType::reason(t_2.p(), top_type);
                                t_2.live()
                            });
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(ExpectSubtype(type_, *optional_const_Type_ptr::op_deref_const(&raw const (*this).widened_type)));
            type_ = *optional_const_Type_ptr::op_deref_const(&raw const (*this).widened_type);
        }
        Stack_const_Type_ptr::Push(stack, type_);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Push(locations, *Stack_DefinitionLocation::Peek(locations, (*this).slot));
    }
}

impl PokeInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut type_ = *Stack_const_Type_ptr::Top(stack);
        if (*this).widened_type.to_bool() {
            rt::ok!(ExpectSubtype(type_, *optional_const_Type_ptr::op_deref_const(&raw const (*this).widened_type)));
            type_ = *optional_const_Type_ptr::op_deref_const(&raw const (*this).widened_type);
        }
        Stack_const_Type_ptr::Poke(stack, (*this).slot, type_);
        Stack_const_Type_ptr::Pop(stack);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Poke(locations, (*this).slot, Stack_DefinitionLocation::Pop(locations));
    }
}

impl DeleteRangeInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        Stack_const_Type_ptr::DeleteRange(stack, (*this).range);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::DeleteRange(locations, (*this).range);
    }
}

impl PushUninitializedInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        Stack_const_Type_ptr::Push(stack, (*this).type_);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl PushBuiltinPointerInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        Stack_const_Type_ptr::Push(stack, (*this).type_);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl NamespaceConstantInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            Stack_const_Type_ptr::PushMany(stack, {
                rt::ok!(LowerType(t_1.p(), Value::type_((*this).constant as *const Value)));
                t_1.live()
            })
        };
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let mut i: usize = 0;
        while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
            Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerType(t_1.p(), Value::type_((*this).constant as *const Value)));
            t_1.live()
        })
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }
}

pub unsafe fn op_shl_NamespaceConstantInstruction_ref(
    os: *mut ostream,
    instruction: *const NamespaceConstantInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(os, c"NamespaceConstant ".as_ptr()),
        NamespaceConstant::external_name((*instruction).constant),
    )
}

impl InstructionBase {
    pub unsafe fn InvalidateTransientTypes(this: *const Self, stack: *mut Stack_const_Type_ptr) {
        let mut current = Stack_const_Type_ptr::begin(stack);
        while current != Stack_const_Type_ptr::end(stack) {
            if ((**(*current as *const *const Type_vtable)).IsTransient)(*current) {
                rt::large!(stream, stringstream);
                stringstream::ctor(stream);
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t_1, string);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            rt::ok!(crate::src::torque::types::op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    (stream as *mut u8).add(16) as *mut ostream,
                                    c"type ".as_ptr()
                                ),
                                *current
                            )),
                            c" is made invalid by transitioning callable invocation at ".as_ptr(),
                        ),
                        {
                            PositionAsString(t_1.p(), (*this).pos);
                            t_1.live()
                        },
                    )
                };
                {
                    rt::temp!(t_2, string);
                    *current = TypeOracle::GetTopType(
                        {
                            stringstream::str__const(t_2.p(), stream);
                            t_2.live()
                        },
                        *current,
                    ) as *const Type;
                }
            }
            current = current.add(1);
        }
    }
}

impl CallIntrinsicInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).intrinsic as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut i = vector_const_Type_ptr::size(&raw const parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type = Stack_const_Type_ptr::Pop(stack);
            let parameter_type = *vector_const_Type_ptr::back(&raw mut parameter_types);
            vector_const_Type_ptr::pop_back(&raw mut parameter_types);
            if arg_type != parameter_type {
                {
                    ReportError_i8_array_ref_c6b9(
                        c"parameter ".as_ptr() as *const [i8; 11],
                        &raw mut i,
                        c": expected type ".as_ptr() as *const [i8; 17],
                        parameter_type,
                        c" but found type ".as_ptr() as *const [i8; 17],
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if Callable::IsTransitioning((*this).intrinsic as *const Callable) {
            rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        }
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            Stack_const_Type_ptr::PushMany(stack, {
                rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).intrinsic as *const Callable)).return_type));
                t_1.live()
            })
        };
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).intrinsic as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(
                t_1.p(),
                locations,
                vector_const_Type_ptr::size(&raw const parameter_types),
            );
            t_1.live()
        };
        let mut i: usize = 0;
        while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
            Stack_DefinitionLocation::Push(
                locations,
                DefinitionLocation::Instruction(this as *const InstructionBase, i),
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).intrinsic as *const Callable)).return_type));
            t_1.live()
        })
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }
}

pub unsafe fn op_shl_CallIntrinsicInstruction_ref(
    os: *mut ostream,
    instruction: *const CallIntrinsicInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(os, c"CallIntrinsic ".as_ptr()),
        Callable::ReadableName((*instruction).intrinsic as *const Callable),
    );
    if !vector_const_Type_ptr::empty(&raw const (*instruction).specialization_types) {
        op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr());
        rt::ok!(PrintCommaSeparatedList_Lambda_vector_const_Type_ptr(
            os,
            &raw const (*instruction).specialization_types,
            &mut op_shl_Lambda_199 { _empty: 0 }
        ));
        op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintCommaSeparatedList_vector_string(os, &raw const (*instruction).constexpr_arguments);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda_199 {
    pub _empty: u8,
}

impl op_shl_Lambda_199 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: *const Type) -> *const Type { type_ }
}

impl CallCsaMacroInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut i = vector_const_Type_ptr::size(&raw const parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type = Stack_const_Type_ptr::Pop(stack);
            let parameter_type = *vector_const_Type_ptr::back(&raw mut parameter_types);
            vector_const_Type_ptr::pop_back(&raw mut parameter_types);
            if arg_type != parameter_type {
                {
                    ReportError_i8_array_ref_c6b9(
                        c"parameter ".as_ptr() as *const [i8; 11],
                        &raw mut i,
                        c": expected type ".as_ptr() as *const [i8; 17],
                        parameter_type,
                        c" but found type ".as_ptr() as *const [i8; 17],
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if Callable::IsTransitioning((*this).macro_ as *const Callable) {
            rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            let mut catch_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut catch_stack, stack);
            let _catch_stack = rt::guard(&raw mut catch_stack);
            Stack_const_Type_ptr::Push(&raw mut catch_stack, rt::ok!(TypeOracle::GetJSAnyType()));
            rt::ok!(Block::SetInputTypes(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                &raw const catch_stack
            ));
        }
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            Stack_const_Type_ptr::PushMany(stack, {
                rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                t_1.live()
            })
        };
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(
                t_1.p(),
                locations,
                vector_const_Type_ptr::size(&raw const parameter_types),
            );
            t_1.live()
        };
        if (*this).catch_block.to_bool() {
            Stack_DefinitionLocation::Push(
                locations,
                *optional_DefinitionLocation::op_deref(&mut rt::ok!(Self::GetExceptionObjectDefinition(this))),
            );
            Block::MergeInputDefinitions(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack_DefinitionLocation::Pop(locations);
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
            Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetExceptionObjectDefinition(this: *const Self) -> optional_DefinitionLocation {
        if !(*this).catch_block.to_bool() {
            return optional_DefinitionLocation::new(nullopt);
        }
        optional_DefinitionLocation::new_DefinitionLocation_0(&mut DefinitionLocation::Instruction(
            this as *const InstructionBase,
            rt::ok!(Self::GetValueDefinitionCount(this)),
        ))
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
            t_1.live()
        })
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }
}

pub unsafe fn op_shl_CallCsaMacroInstruction_ref(
    os: *mut ostream,
    instruction: *const CallCsaMacroInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(os, c"CallCsaMacro ".as_ptr()),
        Callable::ReadableName((*instruction).macro_ as *const Callable),
    );
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintCommaSeparatedList_vector_string(os, &raw const (*instruction).constexpr_arguments);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    if (*instruction).catch_block.to_bool() {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c", catch block ".as_ptr()),
            Block::id(*optional_Block_ptr::op_deref_const(&raw const (*instruction).catch_block)),
        );
    }
    os
}

impl CallCsaMacroAndBranchInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut i = vector_const_Type_ptr::size(&raw const parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type = Stack_const_Type_ptr::Pop(stack);
            let parameter_type = *vector_const_Type_ptr::back(&raw mut parameter_types);
            vector_const_Type_ptr::pop_back(&raw mut parameter_types);
            if arg_type != parameter_type {
                {
                    ReportError_i8_array_ref_c6b9(
                        c"parameter ".as_ptr() as *const [i8; 11],
                        &raw mut i,
                        c": expected type ".as_ptr() as *const [i8; 17],
                        parameter_type,
                        c" but found type ".as_ptr() as *const [i8; 17],
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        if vector_Block_ptr::size(&raw const (*this).label_blocks)
            != LabelDeclarationVector::size(&raw const (*Callable::signature((*this).macro_ as *const Callable)).labels)
        {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_800bb(
                    c"wrong number of labels".as_ptr() as *const [i8; 23]
                );
                return rt::nothing();
            };
        }
        let mut i: usize = 0;
        while i < vector_Block_ptr::size(&raw const (*this).label_blocks) {
            {
                let mut continuation_stack = rt::room!(Stack_const_Type_ptr);
                Stack_const_Type_ptr::ctor(&raw mut continuation_stack, stack);
                let _continuation_stack = rt::guard(&raw mut continuation_stack);
                {
                    rt::temp!(t_1, vector_const_Type_ptr);
                    Stack_const_Type_ptr::PushMany(&raw mut continuation_stack, {
                        rt::ok!(LowerParameterTypes(
                            t_1.p(),
                            &raw const (*LabelDeclarationVector::op_index(
                                &raw const (*Callable::signature((*this).macro_ as *const Callable)).labels,
                                i
                            ))
                            .types
                        ));
                        t_1.live()
                    })
                };
                rt::ok!(Block::SetInputTypes(
                    *vector_Block_ptr::op_index_const(&raw const (*this).label_blocks, i),
                    &raw const continuation_stack
                ));
            }
            i = i.wrapping_add(1);
        }
        if Callable::IsTransitioning((*this).macro_ as *const Callable) {
            rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            let mut catch_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut catch_stack, stack);
            let _catch_stack = rt::guard(&raw mut catch_stack);
            Stack_const_Type_ptr::Push(&raw mut catch_stack, rt::ok!(TypeOracle::GetJSAnyType()));
            rt::ok!(Block::SetInputTypes(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                &raw const catch_stack
            ));
        }
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type != rt::ok!(TypeOracle::GetNeverType())
        {
            let mut return_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut return_stack, stack);
            let _return_stack = rt::guard(&raw mut return_stack);
            {
                rt::temp!(t_2, vector_const_Type_ptr);
                Stack_const_Type_ptr::PushMany(&raw mut return_stack, {
                    rt::ok!(LowerType(t_2.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                    t_2.live()
                })
            };
            if op_eq_Block_ptr((*this).return_continuation, nullopt) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_feafb(
                        c"missing return continuation.".as_ptr() as *const [i8; 29]
                    );
                    return rt::nothing();
                };
            }
            rt::ok!(Block::SetInputTypes(
                *optional_Block_ptr::op_deref_const(&raw const (*this).return_continuation),
                &raw const return_stack
            ));
        } else if !op_eq_Block_ptr((*this).return_continuation, nullopt) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_57db1(
                    c"unreachable return continuation.".as_ptr() as *const [i8; 33]
                );
                return rt::nothing();
            };
        }
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(
                t_1.p(),
                locations,
                vector_const_Type_ptr::size(&raw const parameter_types),
            );
            t_1.live()
        };
        let mut label_index: usize = 0;
        while label_index < vector_Block_ptr::size(&raw const (*this).label_blocks) {
            let count = rt::ok!(Self::GetLabelValueDefinitionCount(this, label_index));
            for i in 0..count {
                Stack_DefinitionLocation::Push(locations, rt::ok!(Self::GetLabelValueDefinition(this, label_index, i)));
            }
            Block::MergeInputDefinitions(
                *vector_Block_ptr::op_index_const(&raw const (*this).label_blocks, label_index),
                locations,
                worklist,
            );
            {
                rt::temp!(t_2, vector_DefinitionLocation);
                Stack_DefinitionLocation::PopMany(t_2.p(), locations, count);
                t_2.live()
            };
            label_index = label_index.wrapping_add(1);
        }
        if (*this).catch_block.to_bool() {
            Stack_DefinitionLocation::Push(
                locations,
                *optional_DefinitionLocation::op_deref(&mut rt::ok!(Self::GetExceptionObjectDefinition(this))),
            );
            Block::MergeInputDefinitions(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack_DefinitionLocation::Pop(locations);
        }
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type != rt::ok!(TypeOracle::GetNeverType())
        {
            if (*this).return_continuation.to_bool() {
                let count = rt::ok!(Self::GetValueDefinitionCount(this));
                for i in 0..count {
                    Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
                }
                Block::MergeInputDefinitions(
                    *optional_Block_ptr::op_deref_const(&raw const (*this).return_continuation),
                    locations,
                    worklist,
                );
                {
                    rt::temp!(t_3, vector_DefinitionLocation);
                    Stack_DefinitionLocation::PopMany(t_3.p(), locations, count);
                    t_3.live()
                };
            }
        }
    }

    pub unsafe fn GetLabelCount(this: *const Self) -> usize { vector_Block_ptr::size(&raw const (*this).label_blocks) }

    pub unsafe fn GetLabelValueDefinitionCount(this: *const Self, label: usize) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerParameterTypes(
                t_1.p(),
                &raw const (*LabelDeclarationVector::op_index(
                    &raw const (*Callable::signature((*this).macro_ as *const Callable)).labels,
                    label
                ))
                .types
            ));
            t_1.live()
        })
    }

    pub unsafe fn GetLabelValueDefinition(this: *const Self, label: usize, index: usize) -> DefinitionLocation {
        let mut offset: usize =
            rt::ok!(Self::GetValueDefinitionCount(this)).wrapping_add(if (*this).catch_block.to_bool() {
                1i32
            } else {
                0i32
            } as usize);
        for label_index in 0..label {
            offset = offset.wrapping_add(rt::ok!(Self::GetLabelValueDefinitionCount(this, label_index)));
        }
        DefinitionLocation::Instruction(this as *const InstructionBase, offset.wrapping_add(index))
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        if (*Callable::signature((*this).macro_ as *const Callable)).return_type == rt::ok!(TypeOracle::GetNeverType())
        {
            return 0;
        }
        if !(*this).return_continuation.to_bool() {
            return 0;
        }
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            vector_const_Type_ptr::size({
                rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).macro_ as *const Callable)).return_type));
                t_1.live()
            })
        }
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }

    pub unsafe fn GetExceptionObjectDefinition(this: *const Self) -> optional_DefinitionLocation {
        if !(*this).catch_block.to_bool() {
            return optional_DefinitionLocation::new(nullopt);
        }
        optional_DefinitionLocation::new_DefinitionLocation_0(&mut DefinitionLocation::Instruction(
            this as *const InstructionBase,
            rt::ok!(Self::GetValueDefinitionCount(this)),
        ))
    }
}

pub unsafe fn op_shl_CallCsaMacroAndBranchInstruction_ref(
    os: *mut ostream,
    instruction: *const CallCsaMacroAndBranchInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(os, c"CallCsaMacroAndBranch ".as_ptr()),
        Callable::ReadableName((*instruction).macro_ as *const Callable),
    );
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    PrintCommaSeparatedList_vector_string(os, &raw const (*instruction).constexpr_arguments);
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    if (*instruction).return_continuation.to_bool() {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c", return continuation ".as_ptr()),
            Block::id(*optional_Block_ptr::op_deref_const(&raw const (*instruction).return_continuation)),
        );
    }
    if !vector_Block_ptr::empty(&raw const (*instruction).label_blocks) {
        op_shl_char_traits_i8_i8_ptr(os, c", label blocks ".as_ptr());
        PrintCommaSeparatedList_Lambda_vector_Block_ptr(
            os,
            &raw const (*instruction).label_blocks,
            &mut op_shl_Lambda_412 { _empty: 0 },
        );
    }
    if (*instruction).catch_block.to_bool() {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c", catch block ".as_ptr()),
            Block::id(*optional_Block_ptr::op_deref_const(&raw const (*instruction).catch_block)),
        );
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda_412 {
    pub _empty: u8,
}

impl op_shl_Lambda_412 {
    #[inline]
    pub unsafe fn call(this: *const Self, block: *mut Block) -> usize { Block::id(block) }
}

impl CallBuiltinInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(vector_const_Type_ptr);
        Stack_const_Type_ptr::PopMany(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        if {
            rt::temp!(t_1, vector_const_Type_ptr);
            !op_eq_const_Type_ptr_2185(&raw const argument_types, {
                rt::ok!(LowerParameterTypes_ParameterTypes_ref(
                    t_1.p(),
                    &raw const (*Callable::signature((*this).builtin as *const Callable)).parameter_types,
                    0
                ));
                t_1.live()
            })
        } {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_4f984(
                    c"wrong argument types".as_ptr() as *const [i8; 21]
                );
                return rt::nothing();
            };
        }
        if Callable::IsTransitioning((*this).builtin as *const Callable) {
            rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            let mut catch_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut catch_stack, stack);
            let _catch_stack = rt::guard(&raw mut catch_stack);
            Stack_const_Type_ptr::Push(&raw mut catch_stack, rt::ok!(TypeOracle::GetJSAnyType()));
            rt::ok!(Block::SetInputTypes(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                &raw const catch_stack
            ));
        }
        {
            rt::temp!(t_2, vector_const_Type_ptr);
            Stack_const_Type_ptr::PushMany(stack, {
                rt::ok!(LowerType(t_2.p(), (*Callable::signature((*this).builtin as *const Callable)).return_type));
                t_2.live()
            })
        };
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(t_1.p(), locations, (*this).argc);
            t_1.live()
        };
        if (*this).catch_block.to_bool() {
            Stack_DefinitionLocation::Push(
                locations,
                *optional_DefinitionLocation::op_deref(&mut rt::ok!(Self::GetExceptionObjectDefinition(this))),
            );
            Block::MergeInputDefinitions(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack_DefinitionLocation::Pop(locations);
        }
        let mut i: usize = 0;
        while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
            Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerType(t_1.p(), (*Callable::signature((*this).builtin as *const Callable)).return_type));
            t_1.live()
        })
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }

    pub unsafe fn GetExceptionObjectDefinition(this: *const Self) -> optional_DefinitionLocation {
        if !(*this).catch_block.to_bool() {
            return optional_DefinitionLocation::new(nullopt);
        }
        optional_DefinitionLocation::new_DefinitionLocation_0(&mut DefinitionLocation::Instruction(
            this as *const InstructionBase,
            rt::ok!(Self::GetValueDefinitionCount(this)),
        ))
    }
}

impl CallBuiltinPointerInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(vector_const_Type_ptr);
        Stack_const_Type_ptr::PopMany(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        let f = BuiltinPointerType::DynamicCast(Stack_const_Type_ptr::Pop(stack) as *const TypeBase);
        if f.is_null() {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_9e329(
                    c"expected function pointer type".as_ptr() as *const [i8; 31]
                );
                return rt::nothing();
            };
        }
        if {
            rt::temp!(t_1, vector_const_Type_ptr);
            !op_eq_const_Type_ptr_2185(&raw const argument_types, {
                rt::ok!(LowerParameterTypes(t_1.p(), BuiltinPointerType::parameter_types(f)));
                t_1.live()
            })
        } {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_4f984(
                    c"wrong argument types".as_ptr() as *const [i8; 21]
                );
                return rt::nothing();
            };
        }
        // TODO(turbofan): Only invalidate transient types if the function pointer
        // type is transitioning.
        rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        {
            rt::temp!(t_2, vector_const_Type_ptr);
            Stack_const_Type_ptr::PushMany(stack, {
                rt::ok!(LowerType(t_2.p(), BuiltinPointerType::return_type(f)));
                t_2.live()
            })
        };
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(t_1.p(), locations, (*this).argc.wrapping_add(1));
            t_1.live()
        };
        let mut i: usize = 0;
        while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
            Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        rt::temp!(t_1, vector_const_Type_ptr);
        vector_const_Type_ptr::size({
            rt::ok!(LowerType(t_1.p(), BuiltinPointerType::return_type((*this).type_)));
            t_1.live()
        })
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }
}

pub unsafe fn op_shl_CallBuiltinInstruction_ref(
    os: *mut ostream,
    instruction: *const CallBuiltinInstruction,
) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(os, c"CallBuiltin ".as_ptr()),
                Callable::ReadableName((*instruction).builtin as *const Callable),
            ),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        op_shl_char_traits_i8_i8_ptr(os, c", is_tailcall".as_ptr());
    }
    if (*instruction).catch_block.to_bool() {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c", catch block ".as_ptr()),
            Block::id(*optional_Block_ptr::op_deref_const(&raw const (*instruction).catch_block)),
        );
    }
    os
}

impl CallRuntimeInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut argument_types = rt::room!(vector_const_Type_ptr);
        Stack_const_Type_ptr::PopMany(&raw mut argument_types, stack, (*this).argc);
        let _argument_types = rt::guard(&raw mut argument_types);
        if {
            rt::temp!(t_1, vector_const_Type_ptr);
            !op_eq_const_Type_ptr_2185(&raw const argument_types, {
                rt::ok!(LowerParameterTypes_ParameterTypes_ref(
                    t_1.p(),
                    &raw const (*Callable::signature((*this).runtime_function as *const Callable)).parameter_types,
                    (*this).argc
                ));
                t_1.live()
            })
        } {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_4f984(
                    c"wrong argument types".as_ptr() as *const [i8; 21]
                );
                return rt::nothing();
            };
        }
        if Callable::IsTransitioning((*this).runtime_function as *const Callable) {
            rt::ok!(InstructionBase::InvalidateTransientTypes(this as *const InstructionBase, stack));
        }
        if (*this).catch_block.to_bool() {
            let mut catch_stack = rt::room!(Stack_const_Type_ptr);
            Stack_const_Type_ptr::ctor(&raw mut catch_stack, stack);
            let _catch_stack = rt::guard(&raw mut catch_stack);
            Stack_const_Type_ptr::Push(&raw mut catch_stack, rt::ok!(TypeOracle::GetJSAnyType()));
            rt::ok!(Block::SetInputTypes(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                &raw const catch_stack
            ));
        }
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            {
                rt::temp!(t_2, vector_const_Type_ptr);
                Stack_const_Type_ptr::PushMany(stack, {
                    rt::ok!(LowerType(t_2.p(), return_type));
                    t_2.live()
                })
            };
        }
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(t_1.p(), locations, (*this).argc);
            t_1.live()
        };
        if (*this).catch_block.to_bool() {
            Stack_DefinitionLocation::Push(
                locations,
                *optional_DefinitionLocation::op_deref(&mut rt::ok!(Self::GetExceptionObjectDefinition(this))),
            );
            Block::MergeInputDefinitions(
                *optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
                locations,
                worklist,
            );
            Stack_DefinitionLocation::Pop(locations);
        }
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            let mut i: usize = 0;
            while i < rt::ok!(Self::GetValueDefinitionCount(this)) {
                Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this, i));
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn GetValueDefinitionCount(this: *const Self) -> usize {
        let return_type = (*Callable::signature((*this).runtime_function as *const Callable)).return_type;
        if return_type == rt::ok!(TypeOracle::GetNeverType()) {
            return 0;
        }
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            vector_const_Type_ptr::size({
                rt::ok!(LowerType(t_1.p(), return_type));
                t_1.live()
            })
        }
    }

    pub unsafe fn GetValueDefinition(this: *const Self, index: usize) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, index)
    }

    pub unsafe fn GetExceptionObjectDefinition(this: *const Self) -> optional_DefinitionLocation {
        if !(*this).catch_block.to_bool() {
            return optional_DefinitionLocation::new(nullopt);
        }
        optional_DefinitionLocation::new_DefinitionLocation_0(&mut DefinitionLocation::Instruction(
            this as *const InstructionBase,
            rt::ok!(Self::GetValueDefinitionCount(this)),
        ))
    }
}

pub unsafe fn op_shl_CallRuntimeInstruction_ref(
    os: *mut ostream,
    instruction: *const CallRuntimeInstruction,
) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(os, c"CallRuntime ".as_ptr()),
                Callable::ReadableName((*instruction).runtime_function as *const Callable),
            ),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        op_shl_char_traits_i8_i8_ptr(os, c", is_tailcall".as_ptr());
    }
    if (*instruction).catch_block.to_bool() {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c", catch block ".as_ptr()),
            Block::id(*optional_Block_ptr::op_deref_const(&raw const (*instruction).catch_block)),
        );
    }
    os
}

impl BranchInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let condition_type = Stack_const_Type_ptr::Pop(stack);
        if condition_type != rt::ok!(TypeOracle::GetBoolType()) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_99680(
                    c"condition has to have type bool".as_ptr() as *const [i8; 32]
                );
                return rt::nothing();
            };
        }
        rt::ok!(Block::SetInputTypes((*this).if_true, stack));
        rt::ok!(Block::SetInputTypes((*this).if_false, stack));
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Pop(locations);
        Block::MergeInputDefinitions((*this).if_true, locations, worklist);
        Block::MergeInputDefinitions((*this).if_false, locations, worklist);
    }
}

pub unsafe fn op_shl_BranchInstruction_ref(os: *mut ostream, instruction: *const BranchInstruction) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(os, c"Branch true: ".as_ptr()),
                Block::id((*instruction).if_true),
            ),
            c", false: ".as_ptr(),
        ),
        Block::id((*instruction).if_false),
    )
}

impl ConstexprBranchInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(Block::SetInputTypes((*this).if_true, stack));
        rt::ok!(Block::SetInputTypes((*this).if_false, stack));
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Block::MergeInputDefinitions((*this).if_true, locations, worklist);
        Block::MergeInputDefinitions((*this).if_false, locations, worklist);
    }
}

pub unsafe fn op_shl_ConstexprBranchInstruction_ref(
    os: *mut ostream,
    instruction: *const ConstexprBranchInstruction,
) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"ConstexprBranch ".as_ptr()),
                        &raw const (*instruction).condition,
                    ),
                    c", true: ".as_ptr(),
                ),
                Block::id((*instruction).if_true),
            ),
            c", false: ".as_ptr(),
        ),
        Block::id((*instruction).if_false),
    )
}

impl GotoInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(Block::SetInputTypes((*this).destination, stack));
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Block::MergeInputDefinitions((*this).destination, locations, worklist);
    }
}

pub unsafe fn op_shl(os: *mut ostream, instruction: *const GotoInstruction) -> *mut ostream {
    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"Goto ".as_ptr()), Block::id((*instruction).destination))
}

impl GotoExternalInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        if vector_string::__Cr_size_const_63bba(&raw const (*this).variable_names) != Stack_const_Type_ptr::Size(stack)
        {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_44917(
                    c"goto external label with wrong parameter count.".as_ptr() as *const [i8; 48],
                );
                return rt::nothing();
            };
        }
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
    }
}

impl ReturnInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        {
            rt::temp!(t_1, vector_const_Type_ptr);
            rt::ok!(ControlFlowGraph::SetReturnType(cfg, {
                Stack_const_Type_ptr::PopMany(t_1.p(), stack, (*this).count);
                t_1.live()
            }));
        }
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(t_1.p(), locations, (*this).count);
            t_1.live()
        };
    }
}

impl PrintErrorInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {}

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
    }
}

impl AbortInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {}

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
    }
}

impl UnsafeCastInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        Stack_const_Type_ptr::Poke(stack, Stack_const_Type_ptr::AboveTop(stack).op_sub(1), (*this).destination_type);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Poke(
            locations,
            Stack_DefinitionLocation::AboveTop(locations).op_sub(1),
            Self::GetValueDefinition(this),
        );
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl LoadReferenceInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(ExpectType(rt::ok!(TypeOracle::GetIntPtrType()), Stack_const_Type_ptr::Pop(stack)));
        rt::ok!(ExpectSubtype(
            Stack_const_Type_ptr::Pop(stack),
            rt::ok!(TypeOracle::GetUnionType_Type_ptr(
                rt::ok!(TypeOracle::GetHeapObjectType()),
                rt::ok!(TypeOracle::GetTaggedZeroPatternType())
            ))
        ));
        Stack_const_Type_ptr::Push(stack, (*this).type_);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl StoreReferenceInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(ExpectSubtype(Stack_const_Type_ptr::Pop(stack), (*this).type_));
        rt::ok!(ExpectType(rt::ok!(TypeOracle::GetIntPtrType()), Stack_const_Type_ptr::Pop(stack)));
        rt::ok!(ExpectSubtype(
            Stack_const_Type_ptr::Pop(stack),
            rt::ok!(TypeOracle::GetUnionType_Type_ptr(
                rt::ok!(TypeOracle::GetHeapObjectType()),
                rt::ok!(TypeOracle::GetTaggedZeroPatternType())
            ))
        ));
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Pop(locations);
    }
}

impl LoadBitFieldInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(ExpectType((*this).bit_field_struct_type, Stack_const_Type_ptr::Pop(stack)));
        Stack_const_Type_ptr::Push(stack, (*this).bit_field.name_and_type.type_);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl StoreBitFieldInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        rt::ok!(ExpectSubtype((*this).bit_field.name_and_type.type_, Stack_const_Type_ptr::Pop(stack)));
        rt::ok!(ExpectType((*this).bit_field_struct_type, Stack_const_Type_ptr::Pop(stack)));
        Stack_const_Type_ptr::Push(stack, (*this).bit_field_struct_type);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Pop(locations);
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

impl MakeLazyNodeInstruction {
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut i = vector_const_Type_ptr::size(&raw const parameter_types).wrapping_sub(1) as isize;
        while i >= 0 {
            let arg_type = Stack_const_Type_ptr::Pop(stack);
            let parameter_type = *vector_const_Type_ptr::back(&raw mut parameter_types);
            vector_const_Type_ptr::pop_back(&raw mut parameter_types);
            if arg_type != parameter_type {
                {
                    ReportError_i8_array_ref_c6b9(
                        c"parameter ".as_ptr() as *const [i8; 11],
                        &raw mut i,
                        c": expected type ".as_ptr() as *const [i8; 17],
                        parameter_type,
                        c" but found type ".as_ptr() as *const [i8; 17],
                        arg_type,
                    );
                    return rt::nothing();
                };
            }
            i = i.wrapping_sub(1);
        }
        Stack_const_Type_ptr::Push(stack, (*this).result_type);
    }

    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerParameterTypes_ParameterTypes_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*this).macro_ as *const Callable)).parameter_types,
            0
        ));
        let _parameter_types = rt::guard(&raw mut parameter_types);
        {
            rt::temp!(t_1, vector_DefinitionLocation);
            Stack_DefinitionLocation::PopMany(
                t_1.p(),
                locations,
                vector_const_Type_ptr::size(&raw const parameter_types),
            );
            t_1.live()
        };
        Stack_DefinitionLocation::Push(locations, Self::GetValueDefinition(this));
    }

    pub unsafe fn GetValueDefinition(this: *const Self) -> DefinitionLocation {
        DefinitionLocation::Instruction(this as *const InstructionBase, 0)
    }
}

pub unsafe fn op_shl_MakeLazyNodeInstruction_ref(
    os: *mut ostream,
    instruction: *const MakeLazyNodeInstruction,
) -> *mut ostream {
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(os, c"MakeLazyNode ".as_ptr()),
                Callable::ReadableName((*instruction).macro_ as *const Callable)
            ),
            c", ".as_ptr()
        ),
        (*instruction).result_type
    ));
    for arg in rt::each(
        vector_string::__Cr_begin_const_b3197(&raw const (*instruction).constexpr_arguments).__i_,
        vector_string::__Cr_end_const_54b6e(&raw const (*instruction).constexpr_arguments).__i_,
    ) {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()), arg);
    }
    os
}

impl CallRuntimeInstruction {
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool {
        (*this).is_tailcall
            || (*Callable::signature((*this).runtime_function as *const Callable)).return_type
                == rt::ok!(TypeOracle::GetNeverType())
    }
}

pub type InstructionKind = i32;
pub mod instruction_kind {
    pub const kPeekInstruction: i32 = 0;
    pub const kPokeInstruction: i32 = 1;
    pub const kDeleteRangeInstruction: i32 = 2;
    pub const kPushUninitializedInstruction: i32 = 3;
    pub const kPushBuiltinPointerInstruction: i32 = 4;
    pub const kLoadReferenceInstruction: i32 = 5;
    pub const kStoreReferenceInstruction: i32 = 6;
    pub const kLoadBitFieldInstruction: i32 = 7;
    pub const kStoreBitFieldInstruction: i32 = 8;
    pub const kCallCsaMacroInstruction: i32 = 9;
    pub const kCallIntrinsicInstruction: i32 = 10;
    pub const kNamespaceConstantInstruction: i32 = 11;
    pub const kCallCsaMacroAndBranchInstruction: i32 = 12;
    pub const kCallBuiltinInstruction: i32 = 13;
    pub const kCallRuntimeInstruction: i32 = 14;
    pub const kCallBuiltinPointerInstruction: i32 = 15;
    pub const kBranchInstruction: i32 = 16;
    pub const kConstexprBranchInstruction: i32 = 17;
    pub const kGotoInstruction: i32 = 18;
    pub const kGotoExternalInstruction: i32 = 19;
    pub const kMakeLazyNodeInstruction: i32 = 20;
    pub const kReturnInstruction: i32 = 21;
    pub const kPrintErrorInstruction: i32 = 22;
    pub const kAbortInstruction: i32 = 23;
    pub const kUnsafeCastInstruction: i32 = 24;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefinitionLocation {
    pub kind_: DefinitionLocation_Kind,
    pub location_: *const rt::c_void,
    pub index_: usize,
}

pub type DefinitionLocation_Kind = i32;
pub mod definition_location_kind {
    pub const kInvalid: i32 = 0;
    pub const kParameter: i32 = 1;
    pub const kPhi: i32 = 2;
    pub const kInstruction: i32 = 3;
}

impl DefinitionLocation {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { kind_: definition_location_kind::kInvalid, location_: std::ptr::null::<rt::c_void>(), index_: 0 }
    }

    #[inline]
    pub unsafe fn Parameter(index: usize) -> Self {
        Self::new_Kind(definition_location_kind::kParameter, std::ptr::null::<rt::c_void>(), index)
    }

    #[inline]
    pub unsafe fn Phi(block: *const Block, index: usize) -> Self {
        Self::new_Kind(definition_location_kind::kPhi, block as *const rt::c_void, index)
    }

    #[inline]
    pub unsafe fn Instruction(instruction: *const InstructionBase, index: usize) -> Self {
        Self::new_Kind(definition_location_kind::kInstruction, instruction as *const rt::c_void, index)
    }

    #[inline]
    pub unsafe fn IsParameter(this: *const Self) -> bool { (*this).kind_ == definition_location_kind::kParameter }

    #[inline]
    pub unsafe fn IsPhi(this: *const Self) -> bool { (*this).kind_ == definition_location_kind::kPhi }

    #[inline]
    pub unsafe fn GetPhiBlock(this: *const Self) -> *const Block { (*this).location_ as *const Block }

    #[inline]
    pub unsafe fn IsPhiFromBlock(this: *const Self, block: *const Block) -> bool {
        Self::IsPhi(this) && Self::GetPhiBlock(this) == block
    }

    #[inline]
    pub unsafe fn GetPhiIndex(this: *const Self) -> usize { (*this).index_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).kind_ != (*other).kind_ {
            return false;
        }
        if (*this).location_ != (*other).location_ {
            return false;
        }
        (*this).index_ == (*other).index_
    }

    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if (*this).kind_ != (*other).kind_ {
            return (*this).kind_ < (*other).kind_;
        }
        if (*this).location_ != (*other).location_ {
            return (*this).location_ < (*other).location_;
        }
        (*this).index_ < (*other).index_
    }

    #[inline]
    pub unsafe fn new_Kind(kind: DefinitionLocation_Kind, location: *const rt::c_void, index: usize) -> Self {
        Self { kind_: kind, location_: location, index_: index }
    }
}

pub static InstructionBase_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque15InstructionBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBase_vtable {
    pub Clone_: unsafe fn(*const InstructionBase) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut InstructionBase, *const InstructionBase),
    pub destroy: unsafe fn(*mut InstructionBase),
    pub delete: unsafe fn(*mut InstructionBase),
    pub TypeInstruction: unsafe fn(*const InstructionBase, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const InstructionBase, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const InstructionBase) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const InstructionBase, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBase {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
}

impl rt::Destroy for InstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionBase) { InstructionBase::dtor(this) }
}

pub static InstructionBase_VTABLE: rt::Const<(rt::VTable<InstructionBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: InstructionBase_TYPE_INFO.p(),
    slots: InstructionBase_vtable {
        Clone_: |p0| rt::pure_virtual(),
        Assign: |p0, p1| rt::pure_virtual(),
        destroy: InstructionBase::dtor,
        delete: |p0| unsafe {
            InstructionBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        TypeInstruction: |p0, p1, p2| rt::pure_virtual(),
        RecomputeDefinitionLocations: |p0, p1, p2| rt::pure_virtual(),
        IsBlockTerminator: InstructionBase::IsBlockTerminator,
        AppendSuccessorBlocks: InstructionBase::AppendSuccessorBlocks,
    },
},));

impl InstructionBase {
    #[inline]
    pub unsafe fn new_InstructionBase_ref(p1: *const Self) -> Self {
        Self { vptr: &raw const InstructionBase_VTABLE.0.0.slots as *const rt::Table, pos: (*p1).pos }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const InstructionBase_VTABLE.0.0.slots as *const rt::Table,
            pos: *ContextualVariable_e4cb::Get(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub kind_: InstructionKind,
    pub instruction_: unique_ptr_InstructionBase,
}

impl rt::Destroy for Instruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut Instruction) { Instruction::dtor(this) }
}

impl Instruction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_InstructionBase::dtor(&raw mut (*this).instruction_); }

    #[inline]
    pub unsafe fn new_AbortInstruction(instr: *mut AbortInstruction) -> Self {
        Self {
            kind_: *AbortInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<AbortInstruction>()) as *mut AbortInstruction;
                AbortInstruction::torque_ctor_AbortInstruction_ref_1e5a2(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_BranchInstruction(instr: *mut BranchInstruction) -> Self {
        Self {
            kind_: *BranchInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<BranchInstruction>()) as *mut BranchInstruction,
                BranchInstruction::torque_new_BranchInstruction_ref_634cb(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallBuiltinInstruction(instr: *mut CallBuiltinInstruction) -> Self {
        Self {
            kind_: *CallBuiltinInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallBuiltinInstruction>()) as *mut CallBuiltinInstruction,
                CallBuiltinInstruction::torque_new_CallBuiltinInstruction_ref_61d02(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallBuiltinPointerInstruction(instr: *mut CallBuiltinPointerInstruction) -> Self {
        Self {
            kind_: *CallBuiltinPointerInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallBuiltinPointerInstruction>()) as *mut CallBuiltinPointerInstruction,
                CallBuiltinPointerInstruction::torque_new_CallBuiltinPointerInstruction_ref_baccf(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallCsaMacroAndBranchInstruction(instr: *mut CallCsaMacroAndBranchInstruction) -> Self {
        Self {
            kind_: *CallCsaMacroAndBranchInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallCsaMacroAndBranchInstruction>())
                    as *mut CallCsaMacroAndBranchInstruction,
                CallCsaMacroAndBranchInstruction::new(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallCsaMacroInstruction(instr: *mut CallCsaMacroInstruction) -> Self {
        Self {
            kind_: *CallCsaMacroInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallCsaMacroInstruction>()) as *mut CallCsaMacroInstruction,
                CallCsaMacroInstruction::new(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallIntrinsicInstruction(instr: *mut CallIntrinsicInstruction) -> Self {
        Self {
            kind_: *CallIntrinsicInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallIntrinsicInstruction>()) as *mut CallIntrinsicInstruction,
                CallIntrinsicInstruction::new(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_CallRuntimeInstruction(instr: *mut CallRuntimeInstruction) -> Self {
        Self {
            kind_: *CallRuntimeInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<CallRuntimeInstruction>()) as *mut CallRuntimeInstruction,
                CallRuntimeInstruction::torque_new_CallRuntimeInstruction_ref_44afa(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_ConstexprBranchInstruction(instr: *mut ConstexprBranchInstruction) -> Self {
        Self {
            kind_: *ConstexprBranchInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<ConstexprBranchInstruction>()) as *mut ConstexprBranchInstruction;
                ConstexprBranchInstruction::torque_ctor_ConstexprBranchInstruction_ref_bf442(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_DeleteRangeInstruction(instr: *mut DeleteRangeInstruction) -> Self {
        Self {
            kind_: *DeleteRangeInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<DeleteRangeInstruction>()) as *mut DeleteRangeInstruction,
                DeleteRangeInstruction::torque_new_DeleteRangeInstruction_ref_34913(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_GotoExternalInstruction(instr: *mut GotoExternalInstruction) -> Self {
        Self {
            kind_: *GotoExternalInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<GotoExternalInstruction>()) as *mut GotoExternalInstruction;
                GotoExternalInstruction::torque_ctor_GotoExternalInstruction_ref_22d3d(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_GotoInstruction(instr: *mut GotoInstruction) -> Self {
        Self {
            kind_: *GotoInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<GotoInstruction>()) as *mut GotoInstruction,
                GotoInstruction::torque_new_GotoInstruction_ref_963a4(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_LoadBitFieldInstruction(instr: *mut LoadBitFieldInstruction) -> Self {
        Self {
            kind_: *LoadBitFieldInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<LoadBitFieldInstruction>()) as *mut LoadBitFieldInstruction;
                LoadBitFieldInstruction::torque_ctor_LoadBitFieldInstruction_ref_f60c6(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_LoadReferenceInstruction(instr: *mut LoadReferenceInstruction) -> Self {
        Self {
            kind_: *LoadReferenceInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<LoadReferenceInstruction>()) as *mut LoadReferenceInstruction,
                LoadReferenceInstruction::torque_new_LoadReferenceInstruction_ref_bc255(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_MakeLazyNodeInstruction(instr: *mut MakeLazyNodeInstruction) -> Self {
        Self {
            kind_: *MakeLazyNodeInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<MakeLazyNodeInstruction>()) as *mut MakeLazyNodeInstruction,
                MakeLazyNodeInstruction::new(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_NamespaceConstantInstruction(instr: *mut NamespaceConstantInstruction) -> Self {
        Self {
            kind_: *NamespaceConstantInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<NamespaceConstantInstruction>()) as *mut NamespaceConstantInstruction,
                NamespaceConstantInstruction::torque_new_NamespaceConstantInstruction_ref_c6190(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_PeekInstruction(instr: *mut PeekInstruction) -> Self {
        Self {
            kind_: *PeekInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<PeekInstruction>()) as *mut PeekInstruction,
                PeekInstruction::torque_new_PeekInstruction_ref_b0c7d(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_PokeInstruction(instr: *mut PokeInstruction) -> Self {
        Self {
            kind_: *PokeInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<PokeInstruction>()) as *mut PokeInstruction,
                PokeInstruction::torque_new_PokeInstruction_ref_a392d(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_PrintErrorInstruction(instr: *mut PrintErrorInstruction) -> Self {
        Self {
            kind_: *PrintErrorInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<PrintErrorInstruction>()) as *mut PrintErrorInstruction;
                PrintErrorInstruction::torque_ctor_PrintErrorInstruction_ref_0c23d(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_PushBuiltinPointerInstruction(instr: *mut PushBuiltinPointerInstruction) -> Self {
        Self {
            kind_: *PushBuiltinPointerInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 =
                    rt::operator_new(size_of::<PushBuiltinPointerInstruction>()) as *mut PushBuiltinPointerInstruction;
                PushBuiltinPointerInstruction::torque_ctor_PushBuiltinPointerInstruction_ref_94f3b(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_PushUninitializedInstruction(instr: *mut PushUninitializedInstruction) -> Self {
        Self {
            kind_: *PushUninitializedInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<PushUninitializedInstruction>()) as *mut PushUninitializedInstruction,
                PushUninitializedInstruction::torque_new_PushUninitializedInstruction_ref_ac64b(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_ReturnInstruction(instr: *mut ReturnInstruction) -> Self {
        Self {
            kind_: *ReturnInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<ReturnInstruction>()) as *mut ReturnInstruction,
                ReturnInstruction::torque_new_ReturnInstruction_ref_432e8(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_StoreBitFieldInstruction(instr: *mut StoreBitFieldInstruction) -> Self {
        Self {
            kind_: *StoreBitFieldInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0({
                let p_1 = rt::operator_new(size_of::<StoreBitFieldInstruction>()) as *mut StoreBitFieldInstruction;
                StoreBitFieldInstruction::torque_ctor_StoreBitFieldInstruction_ref_de31b(p_1, instr);
                p_1
            }
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_StoreReferenceInstruction(instr: *mut StoreReferenceInstruction) -> Self {
        Self {
            kind_: *StoreReferenceInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<StoreReferenceInstruction>()) as *mut StoreReferenceInstruction,
                StoreReferenceInstruction::torque_new_StoreReferenceInstruction_ref_ad2d9(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn new_UnsafeCastInstruction(instr: *mut UnsafeCastInstruction) -> Self {
        Self {
            kind_: *UnsafeCastInstruction_kKind.p(),
            instruction_: unique_ptr_InstructionBase::new_default_delete_InstructionBase_0(rt::new_at(
                rt::operator_new(size_of::<UnsafeCastInstruction>()) as *mut UnsafeCastInstruction,
                UnsafeCastInstruction::torque_new_UnsafeCastInstruction_ref_eb356(instr),
            )
                as *mut InstructionBase),
        }
    }

    #[inline]
    pub unsafe fn Cast_AbortInstruction(this: *const Self) -> *const AbortInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const AbortInstruction
    }

    #[inline]
    pub unsafe fn Cast_BranchInstruction(this: *const Self) -> *const BranchInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const BranchInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallBuiltinInstruction(this: *const Self) -> *const CallBuiltinInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallBuiltinInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallBuiltinPointerInstruction(this: *const Self) -> *const CallBuiltinPointerInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallBuiltinPointerInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallCsaMacroAndBranchInstruction(this: *const Self) -> *const CallCsaMacroAndBranchInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallCsaMacroAndBranchInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallCsaMacroInstruction(this: *const Self) -> *const CallCsaMacroInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallCsaMacroInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallIntrinsicInstruction(this: *const Self) -> *const CallIntrinsicInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallIntrinsicInstruction
    }

    #[inline]
    pub unsafe fn Cast_CallRuntimeInstruction(this: *const Self) -> *const CallRuntimeInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const CallRuntimeInstruction
    }

    #[inline]
    pub unsafe fn Cast_ConstexprBranchInstruction(this: *const Self) -> *const ConstexprBranchInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const ConstexprBranchInstruction
    }

    #[inline]
    pub unsafe fn Cast_DeleteRangeInstruction(this: *const Self) -> *const DeleteRangeInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const DeleteRangeInstruction
    }

    #[inline]
    pub unsafe fn Cast_GotoExternalInstruction(this: *const Self) -> *const GotoExternalInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const GotoExternalInstruction
    }

    #[inline]
    pub unsafe fn Cast_GotoInstruction(this: *const Self) -> *const GotoInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const GotoInstruction
    }

    #[inline]
    pub unsafe fn Cast_LoadBitFieldInstruction(this: *const Self) -> *const LoadBitFieldInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const LoadBitFieldInstruction
    }

    #[inline]
    pub unsafe fn Cast_LoadReferenceInstruction(this: *const Self) -> *const LoadReferenceInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const LoadReferenceInstruction
    }

    #[inline]
    pub unsafe fn Cast_MakeLazyNodeInstruction(this: *const Self) -> *const MakeLazyNodeInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const MakeLazyNodeInstruction
    }

    #[inline]
    pub unsafe fn Cast_NamespaceConstantInstruction(this: *const Self) -> *const NamespaceConstantInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const NamespaceConstantInstruction
    }

    #[inline]
    pub unsafe fn Cast_PeekInstruction(this: *const Self) -> *const PeekInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const PeekInstruction
    }

    #[inline]
    pub unsafe fn Cast_PokeInstruction(this: *const Self) -> *const PokeInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const PokeInstruction
    }

    #[inline]
    pub unsafe fn Cast_PrintErrorInstruction(this: *const Self) -> *const PrintErrorInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const PrintErrorInstruction
    }

    #[inline]
    pub unsafe fn Cast_PushBuiltinPointerInstruction(this: *const Self) -> *const PushBuiltinPointerInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const PushBuiltinPointerInstruction
    }

    #[inline]
    pub unsafe fn Cast_PushUninitializedInstruction(this: *const Self) -> *const PushUninitializedInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const PushUninitializedInstruction
    }

    #[inline]
    pub unsafe fn Cast_ReturnInstruction(this: *const Self) -> *const ReturnInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const ReturnInstruction
    }

    #[inline]
    pub unsafe fn Cast_StoreBitFieldInstruction(this: *const Self) -> *const StoreBitFieldInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const StoreBitFieldInstruction
    }

    #[inline]
    pub unsafe fn Cast_StoreReferenceInstruction(this: *const Self) -> *const StoreReferenceInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const StoreReferenceInstruction
    }

    #[inline]
    pub unsafe fn Cast_UnsafeCastInstruction(this: *const Self) -> *const UnsafeCastInstruction {
        (*this).instruction_.op_deref_InstructionBase_ptr_0() as *const UnsafeCastInstruction
    }

    #[inline]
    pub unsafe fn Is_GotoInstruction(this: *const Self) -> bool { (*this).kind_ == *GotoInstruction_kKind.p() }

    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            kind_: (*other).kind_,
            instruction_: {
                let this_1 = (*other).instruction_.op_arrow() as *const InstructionBase;
                ((**(this_1 as *const *const InstructionBase_vtable)).Clone_)(this_1)
            },
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if (*this).kind_ == (*other).kind_ {
            let this_1 = (*this).instruction_.op_arrow();
            ((**(this_1 as *const *const InstructionBase_vtable)).Assign)(
                this_1,
                (*other).instruction_.op_deref_InstructionBase_ptr_0(),
            );
        } else {
            (*this).kind_ = (*other).kind_;
            unique_ptr_InstructionBase::op_assign(
                &raw mut (*this).instruction_,
                &mut rt::scoped({
                    let this_2 = (*other).instruction_.op_arrow() as *const InstructionBase;
                    ((**(this_2 as *const *const InstructionBase_vtable)).Clone_)(this_2)
                })
                .0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> InstructionKind { (*this).kind_ }

    #[inline]
    pub unsafe fn TypeInstruction(this: *const Self, stack: *mut Stack_const_Type_ptr, cfg: *mut ControlFlowGraph) {
        let this_1 = (*this).instruction_.op_arrow() as *const InstructionBase;
        rt::ok!(((**(this_1 as *const *const InstructionBase_vtable)).TypeInstruction)(this_1, stack, cfg));
    }

    #[inline]
    pub unsafe fn RecomputeDefinitionLocations(
        this: *const Self,
        locations: *mut Stack_DefinitionLocation,
        worklist: *mut Worklist_Block_ptr,
    ) {
        let this_1 = (*this).instruction_.op_arrow() as *const InstructionBase;
        rt::ok!(((**(this_1 as *const *const InstructionBase_vtable)).RecomputeDefinitionLocations)(
            this_1, locations, worklist
        ));
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const InstructionBase { (*this).instruction_.get() }
}

pub static PeekInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15PeekInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstruction_vtable {
    pub Clone_: unsafe fn(*const PeekInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut PeekInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PeekInstruction),
    pub delete: unsafe fn(*mut PeekInstruction),
    pub TypeInstruction: unsafe fn(*const PeekInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const PeekInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const PeekInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const PeekInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeekInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional_const_Type_ptr,
}

impl rt::Destroy for PeekInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PeekInstruction) { PeekInstruction::dtor(this) }
}

pub static PeekInstruction_VTABLE: rt::Const<(rt::VTable<PeekInstruction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PeekInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: PeekInstruction_vtable {
        Clone_: PeekInstruction::Clone_,
        Assign: PeekInstruction::Assign,
        destroy: PeekInstruction::dtor,
        delete: |p0| unsafe {
            PeekInstruction::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        TypeInstruction: PeekInstruction::TypeInstruction,
        RecomputeDefinitionLocations: PeekInstruction::RecomputeDefinitionLocations,
        IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
        AppendSuccessorBlocks: |p0, p1| unsafe {
            InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
        },
    },
},));

impl PeekInstruction {
    #[inline]
    pub unsafe fn torque_new_PeekInstruction_ref_16079(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PeekInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_PeekInstruction_ref_b0c7d(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PeekInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).slot = (*p1).slot;
        (*this).widened_type = (*p1).widened_type;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new_BottomOffset(slot: BottomOffset, widened_type: optional_const_Type_ptr) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.base.vptr = &raw const PeekInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_PeekInstruction_ref(os: *mut ostream, instruction: *const PeekInstruction) -> *mut ostream {
    op_shl_BottomOffset(op_shl_char_traits_i8_i8_ptr(os, c"Peek ".as_ptr()), (*instruction).slot);
    if (*instruction).widened_type.to_bool() {
        rt::ok!(crate::src::torque::types::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            *optional_const_Type_ptr::op_deref_const(&raw const (*instruction).widened_type)
        ));
    }
    os
}

pub static PokeInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15PokeInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstruction_vtable {
    pub Clone_: unsafe fn(*const PokeInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut PokeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PokeInstruction),
    pub delete: unsafe fn(*mut PokeInstruction),
    pub TypeInstruction: unsafe fn(*const PokeInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const PokeInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const PokeInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const PokeInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeInstruction {
    pub base: InstructionBase,
    pub slot: BottomOffset,
    pub widened_type: optional_const_Type_ptr,
}

impl rt::Destroy for PokeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PokeInstruction) { PokeInstruction::dtor(this) }
}

pub static PokeInstruction_VTABLE: rt::Const<(rt::VTable<PokeInstruction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PokeInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: PokeInstruction_vtable {
        Clone_: PokeInstruction::Clone_,
        Assign: PokeInstruction::Assign,
        destroy: PokeInstruction::dtor,
        delete: |p0| unsafe {
            PokeInstruction::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        TypeInstruction: PokeInstruction::TypeInstruction,
        RecomputeDefinitionLocations: PokeInstruction::RecomputeDefinitionLocations,
        IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
        AppendSuccessorBlocks: |p0, p1| unsafe {
            InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
        },
    },
},));

impl PokeInstruction {
    #[inline]
    pub unsafe fn torque_new_PokeInstruction_ref_7c58b(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PokeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_PokeInstruction_ref_a392d(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            slot: (*p1).slot,
            widened_type: (*p1).widened_type,
        };
        this.base.vptr = &raw const PokeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).slot = (*p1).slot;
        (*this).widened_type = (*p1).widened_type;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new_BottomOffset(slot: BottomOffset, widened_type: optional_const_Type_ptr) -> Self {
        let mut this = Self { base: InstructionBase::new(), slot, widened_type };
        this.base.vptr = &raw const PokeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_PokeInstruction_ref(os: *mut ostream, instruction: *const PokeInstruction) -> *mut ostream {
    op_shl_BottomOffset(op_shl_char_traits_i8_i8_ptr(os, c"Poke ".as_ptr()), (*instruction).slot);
    if (*instruction).widened_type.to_bool() {
        rt::ok!(crate::src::torque::types::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            *optional_const_Type_ptr::op_deref_const(&raw const (*instruction).widened_type)
        ));
    }
    os
}

pub static DeleteRangeInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22DeleteRangeInstructionE", InstructionBase_TYPE_INFO.p()),
);

// Preserve the top {preserved_slots} number of slots, and delete
// {deleted_slots} number or slots below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstruction_vtable {
    pub Clone_: unsafe fn(*const DeleteRangeInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut DeleteRangeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut DeleteRangeInstruction),
    pub delete: unsafe fn(*mut DeleteRangeInstruction),
    pub TypeInstruction: unsafe fn(*const DeleteRangeInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const DeleteRangeInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const DeleteRangeInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const DeleteRangeInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteRangeInstruction {
    pub base: InstructionBase,
    pub range: StackRange,
}

impl rt::Destroy for DeleteRangeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeleteRangeInstruction) { DeleteRangeInstruction::dtor(this) }
}

pub static DeleteRangeInstruction_VTABLE: rt::Const<(rt::VTable<DeleteRangeInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DeleteRangeInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DeleteRangeInstruction_vtable {
            Clone_: DeleteRangeInstruction::Clone_,
            Assign: DeleteRangeInstruction::Assign,
            destroy: DeleteRangeInstruction::dtor,
            delete: |p0| unsafe {
                DeleteRangeInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: DeleteRangeInstruction::TypeInstruction,
            RecomputeDefinitionLocations: DeleteRangeInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl DeleteRangeInstruction {
    #[inline]
    pub unsafe fn torque_new_DeleteRangeInstruction_ref_81a6c(p1: *const Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase), range: (*p1).range };
        this.base.vptr = &raw const DeleteRangeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_DeleteRangeInstruction_ref_34913(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base), range: (*p1).range };
        this.base.vptr = &raw const DeleteRangeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).range = (*p1).range;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(range: StackRange) -> Self {
        let mut this = Self { base: InstructionBase::new(), range };
        this.base.vptr = &raw const DeleteRangeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_DeleteRangeInstruction_ref(
    os: *mut ostream,
    instruction: *const DeleteRangeInstruction,
) -> *mut ostream {
    crate::src::torque::utils::op_shl(op_shl_char_traits_i8_i8_ptr(os, c"DeleteRange ".as_ptr()), (*instruction).range)
}

pub static PushUninitializedInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque28PushUninitializedInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstruction_vtable {
    pub Clone_: unsafe fn(*const PushUninitializedInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut PushUninitializedInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushUninitializedInstruction),
    pub delete: unsafe fn(*mut PushUninitializedInstruction),
    pub TypeInstruction:
        unsafe fn(*const PushUninitializedInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const PushUninitializedInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const PushUninitializedInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const PushUninitializedInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushUninitializedInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
}

impl rt::Destroy for PushUninitializedInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushUninitializedInstruction) { PushUninitializedInstruction::dtor(this) }
}

pub static PushUninitializedInstruction_VTABLE: rt::Const<(rt::VTable<PushUninitializedInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PushUninitializedInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PushUninitializedInstruction_vtable {
            Clone_: PushUninitializedInstruction::Clone_,
            Assign: PushUninitializedInstruction::Assign,
            destroy: PushUninitializedInstruction::dtor,
            delete: |p0| unsafe {
                PushUninitializedInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: PushUninitializedInstruction::TypeInstruction,
            RecomputeDefinitionLocations: PushUninitializedInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl PushUninitializedInstruction {
    #[inline]
    pub unsafe fn torque_new_PushUninitializedInstruction_ref_b6477(p1: *const Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase), type_: (*p1).type_ };
        this.base.vptr = &raw const PushUninitializedInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_PushUninitializedInstruction_ref_ac64b(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base), type_: (*p1).type_ };
        this.base.vptr = &raw const PushUninitializedInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(type_: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.base.vptr = &raw const PushUninitializedInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_PushUninitializedInstruction_ref(
    os: *mut ostream,
    instruction: *const PushUninitializedInstruction,
) -> *mut ostream {
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"PushUninitialized ".as_ptr()),
        (*instruction).type_
    ))
}

pub static PushBuiltinPointerInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque29PushBuiltinPointerInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstruction_vtable {
    pub Clone_: unsafe fn(*const PushBuiltinPointerInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut PushBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut PushBuiltinPointerInstruction),
    pub TypeInstruction:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const PushBuiltinPointerInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const PushBuiltinPointerInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const PushBuiltinPointerInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushBuiltinPointerInstruction {
    pub base: InstructionBase,
    pub external_name: string,
    pub type_: *const Type,
}

impl rt::Destroy for PushBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushBuiltinPointerInstruction) { PushBuiltinPointerInstruction::dtor(this) }
}

pub static PushBuiltinPointerInstruction_VTABLE: rt::Const<(rt::VTable<PushBuiltinPointerInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PushBuiltinPointerInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PushBuiltinPointerInstruction_vtable {
            Clone_: PushBuiltinPointerInstruction::Clone_,
            Assign: PushBuiltinPointerInstruction::Assign,
            destroy: PushBuiltinPointerInstruction::dtor,
            delete: |p0| unsafe {
                PushBuiltinPointerInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: PushBuiltinPointerInstruction::TypeInstruction,
            RecomputeDefinitionLocations: PushBuiltinPointerInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl PushBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn torque_ctor_PushBuiltinPointerInstruction_ref_373d5(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const PushBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).external_name, &raw const (*p1).external_name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn torque_ctor_PushBuiltinPointerInstruction_ref_94f3b(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const PushBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_name, &raw mut (*p1).external_name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).external_name, &raw const (*p1).external_name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PushBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).external_name);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, external_name: *mut string, type_: *const Type) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const PushBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_name, external_name);
        (*this).type_ = type_;
    }
}

#[inline]
pub unsafe fn op_shl_PushBuiltinPointerInstruction_ref(
    os: *mut ostream,
    instruction: *const PushBuiltinPointerInstruction,
) -> *mut ostream {
    rt::temp!(t_1, string);
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"PushBuiltinPointer ".as_ptr()), {
                StringLiteralQuote(t_1.p(), &raw const (*instruction).external_name);
                t_1.live()
            }),
            c", ".as_ptr()
        ),
        (*instruction).type_
    ))
}

pub static NamespaceConstantInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque28NamespaceConstantInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstruction_vtable {
    pub Clone_: unsafe fn(*const NamespaceConstantInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut NamespaceConstantInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut NamespaceConstantInstruction),
    pub delete: unsafe fn(*mut NamespaceConstantInstruction),
    pub TypeInstruction:
        unsafe fn(*const NamespaceConstantInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const NamespaceConstantInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const NamespaceConstantInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const NamespaceConstantInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstantInstruction {
    pub base: InstructionBase,
    pub constant: *mut NamespaceConstant,
}

impl rt::Destroy for NamespaceConstantInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceConstantInstruction) { NamespaceConstantInstruction::dtor(this) }
}

pub static NamespaceConstantInstruction_VTABLE: rt::Const<(rt::VTable<NamespaceConstantInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NamespaceConstantInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceConstantInstruction_vtable {
            Clone_: NamespaceConstantInstruction::Clone_,
            Assign: NamespaceConstantInstruction::Assign,
            destroy: NamespaceConstantInstruction::dtor,
            delete: |p0| unsafe {
                NamespaceConstantInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: NamespaceConstantInstruction::TypeInstruction,
            RecomputeDefinitionLocations: NamespaceConstantInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl NamespaceConstantInstruction {
    #[inline]
    pub unsafe fn torque_new_NamespaceConstantInstruction_ref_192af(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            constant: (*p1).constant,
        };
        this.base.vptr = &raw const NamespaceConstantInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_NamespaceConstantInstruction_ref_c6190(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base), constant: (*p1).constant };
        this.base.vptr = &raw const NamespaceConstantInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).constant = (*p1).constant;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(constant: *mut NamespaceConstant) -> Self {
        let mut this = Self { base: InstructionBase::new(), constant };
        this.base.vptr = &raw const NamespaceConstantInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static LoadReferenceInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24LoadReferenceInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstruction_vtable {
    pub Clone_: unsafe fn(*const LoadReferenceInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut LoadReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadReferenceInstruction),
    pub delete: unsafe fn(*mut LoadReferenceInstruction),
    pub TypeInstruction: unsafe fn(*const LoadReferenceInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const LoadReferenceInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const LoadReferenceInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const LoadReferenceInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadReferenceInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
    pub synchronization: FieldSynchronization,
}

impl rt::Destroy for LoadReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadReferenceInstruction) { LoadReferenceInstruction::dtor(this) }
}

pub static LoadReferenceInstruction_VTABLE: rt::Const<(rt::VTable<LoadReferenceInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LoadReferenceInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LoadReferenceInstruction_vtable {
            Clone_: LoadReferenceInstruction::Clone_,
            Assign: LoadReferenceInstruction::Assign,
            destroy: LoadReferenceInstruction::dtor,
            delete: |p0| unsafe {
                LoadReferenceInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: LoadReferenceInstruction::TypeInstruction,
            RecomputeDefinitionLocations: LoadReferenceInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl LoadReferenceInstruction {
    #[inline]
    pub unsafe fn torque_new_LoadReferenceInstruction_ref_dc726(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            type_: (*p1).type_,
            synchronization: (*p1).synchronization,
        };
        this.base.vptr = &raw const LoadReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_LoadReferenceInstruction_ref_bc255(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            type_: (*p1).type_,
            synchronization: (*p1).synchronization,
        };
        this.base.vptr = &raw const LoadReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new_Type_ptr(type_: *const Type, synchronization: FieldSynchronization) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_, synchronization };
        this.base.vptr = &raw const LoadReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_LoadReferenceInstruction_ref(
    os: *mut ostream,
    instruction: *const LoadReferenceInstruction,
) -> *mut ostream {
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"LoadReference ".as_ptr()),
        (*instruction).type_
    ))
}

pub static StoreReferenceInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque25StoreReferenceInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstruction_vtable {
    pub Clone_: unsafe fn(*const StoreReferenceInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut StoreReferenceInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreReferenceInstruction),
    pub delete: unsafe fn(*mut StoreReferenceInstruction),
    pub TypeInstruction: unsafe fn(*const StoreReferenceInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const StoreReferenceInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const StoreReferenceInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const StoreReferenceInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreReferenceInstruction {
    pub base: InstructionBase,
    pub type_: *const Type,
}

impl rt::Destroy for StoreReferenceInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreReferenceInstruction) { StoreReferenceInstruction::dtor(this) }
}

pub static StoreReferenceInstruction_VTABLE: rt::Const<(rt::VTable<StoreReferenceInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StoreReferenceInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StoreReferenceInstruction_vtable {
            Clone_: StoreReferenceInstruction::Clone_,
            Assign: StoreReferenceInstruction::Assign,
            destroy: StoreReferenceInstruction::dtor,
            delete: |p0| unsafe {
                StoreReferenceInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: StoreReferenceInstruction::TypeInstruction,
            RecomputeDefinitionLocations: StoreReferenceInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl StoreReferenceInstruction {
    #[inline]
    pub unsafe fn torque_new_StoreReferenceInstruction_ref_e2c5a(p1: *const Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase), type_: (*p1).type_ };
        this.base.vptr = &raw const StoreReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_StoreReferenceInstruction_ref_ad2d9(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base), type_: (*p1).type_ };
        this.base.vptr = &raw const StoreReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(type_: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), type_ };
        this.base.vptr = &raw const StoreReferenceInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_StoreReferenceInstruction_ref(
    os: *mut ostream,
    instruction: *const StoreReferenceInstruction,
) -> *mut ostream {
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"StoreReference ".as_ptr()),
        (*instruction).type_
    ))
}

pub static LoadBitFieldInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23LoadBitFieldInstructionE", InstructionBase_TYPE_INFO.p()),
);

// Pops a bitfield struct; pushes a bitfield value extracted from it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstruction_vtable {
    pub Clone_: unsafe fn(*const LoadBitFieldInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut LoadBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut LoadBitFieldInstruction),
    pub delete: unsafe fn(*mut LoadBitFieldInstruction),
    pub TypeInstruction: unsafe fn(*const LoadBitFieldInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const LoadBitFieldInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const LoadBitFieldInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const LoadBitFieldInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: *const Type,
    pub bit_field: BitField,
}

impl rt::Destroy for LoadBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadBitFieldInstruction) { LoadBitFieldInstruction::dtor(this) }
}

pub static LoadBitFieldInstruction_VTABLE: rt::Const<(rt::VTable<LoadBitFieldInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LoadBitFieldInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LoadBitFieldInstruction_vtable {
            Clone_: LoadBitFieldInstruction::Clone_,
            Assign: LoadBitFieldInstruction::Assign,
            destroy: LoadBitFieldInstruction::dtor,
            delete: |p0| unsafe {
                LoadBitFieldInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: LoadBitFieldInstruction::TypeInstruction,
            RecomputeDefinitionLocations: LoadBitFieldInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl LoadBitFieldInstruction {
    #[inline]
    pub unsafe fn torque_ctor_LoadBitFieldInstruction_ref_6979b(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const LoadBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_107a4(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
    }

    #[inline]
    pub unsafe fn torque_ctor_LoadBitFieldInstruction_ref_f60c6(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const LoadBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_aa5a1(&raw mut (*this).bit_field, &raw mut (*p1).bit_field);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_op_assign_BitField_ref_884bd(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const LoadBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        BitField::dtor(&raw mut (*this).bit_field);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_Type_ptr(this: *mut Self, bit_field_struct_type: *const Type, bit_field: *mut BitField) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const LoadBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_aa5a1(&raw mut (*this).bit_field, bit_field);
    }
}

#[inline]
pub unsafe fn op_shl_LoadBitFieldInstruction_ref(
    os: *mut ostream,
    instruction: *const LoadBitFieldInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(
            rt::ok!(crate::src::torque::types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"LoadBitField ".as_ptr()),
                (*instruction).bit_field_struct_type
            )),
            c", ".as_ptr(),
        ),
        &raw const (*instruction).bit_field.name_and_type.name,
    )
}

pub static StoreBitFieldInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24StoreBitFieldInstructionE", InstructionBase_TYPE_INFO.p()),
);

// Pops a bitfield value and a bitfield struct; pushes a new bitfield struct
// containing the updated value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstruction_vtable {
    pub Clone_: unsafe fn(*const StoreBitFieldInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut StoreBitFieldInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut StoreBitFieldInstruction),
    pub delete: unsafe fn(*mut StoreBitFieldInstruction),
    pub TypeInstruction: unsafe fn(*const StoreBitFieldInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const StoreBitFieldInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const StoreBitFieldInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const StoreBitFieldInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreBitFieldInstruction {
    pub base: InstructionBase,
    pub bit_field_struct_type: *const Type,
    pub bit_field: BitField,
    // Allows skipping the mask step if we know the starting value is zero.
    pub starts_as_zero: bool,
}

impl rt::Destroy for StoreBitFieldInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreBitFieldInstruction) { StoreBitFieldInstruction::dtor(this) }
}

pub static StoreBitFieldInstruction_VTABLE: rt::Const<(rt::VTable<StoreBitFieldInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StoreBitFieldInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StoreBitFieldInstruction_vtable {
            Clone_: StoreBitFieldInstruction::Clone_,
            Assign: StoreBitFieldInstruction::Assign,
            destroy: StoreBitFieldInstruction::dtor,
            delete: |p0| unsafe {
                StoreBitFieldInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: StoreBitFieldInstruction::TypeInstruction,
            RecomputeDefinitionLocations: StoreBitFieldInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl StoreBitFieldInstruction {
    #[inline]
    pub unsafe fn torque_ctor_StoreBitFieldInstruction_ref_d5135(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const StoreBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_107a4(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
    }

    #[inline]
    pub unsafe fn torque_ctor_StoreBitFieldInstruction_ref_de31b(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const StoreBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_aa5a1(&raw mut (*this).bit_field, &raw mut (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).bit_field_struct_type = (*p1).bit_field_struct_type;
        BitField::torque_op_assign_BitField_ref_884bd(&raw mut (*this).bit_field, &raw const (*p1).bit_field);
        (*this).starts_as_zero = (*p1).starts_as_zero;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StoreBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        BitField::dtor(&raw mut (*this).bit_field);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_Type_ptr(
        this: *mut Self,
        bit_field_struct_type: *const Type,
        bit_field: *mut BitField,
        starts_as_zero: bool,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const StoreBitFieldInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_field_struct_type = bit_field_struct_type;
        BitField::torque_ctor_BitField_ref_aa5a1(&raw mut (*this).bit_field, bit_field);
        (*this).starts_as_zero = starts_as_zero;
    }
}

#[inline]
pub unsafe fn op_shl_StoreBitFieldInstruction_ref(
    os: *mut ostream,
    instruction: *const StoreBitFieldInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(
            rt::ok!(crate::src::torque::types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"StoreBitField ".as_ptr()),
                (*instruction).bit_field_struct_type
            )),
            c", ".as_ptr(),
        ),
        &raw const (*instruction).bit_field.name_and_type.name,
    );
    if (*instruction).starts_as_zero {
        op_shl_char_traits_i8_i8_ptr(os, c", starts_as_zero".as_ptr());
    }
    os
}

pub static CallIntrinsicInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque24CallIntrinsicInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstruction_vtable {
    pub Clone_: unsafe fn(*const CallIntrinsicInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallIntrinsicInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallIntrinsicInstruction),
    pub delete: unsafe fn(*mut CallIntrinsicInstruction),
    pub TypeInstruction: unsafe fn(*const CallIntrinsicInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallIntrinsicInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallIntrinsicInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallIntrinsicInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIntrinsicInstruction {
    pub base: InstructionBase,
    pub intrinsic: *mut Intrinsic,
    pub specialization_types: vector_const_Type_ptr,
    pub constexpr_arguments: vector_string,
}

impl rt::Destroy for CallIntrinsicInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIntrinsicInstruction) { CallIntrinsicInstruction::dtor(this) }
}

pub static CallIntrinsicInstruction_VTABLE: rt::Const<(rt::VTable<CallIntrinsicInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallIntrinsicInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallIntrinsicInstruction_vtable {
            Clone_: CallIntrinsicInstruction::Clone_,
            Assign: CallIntrinsicInstruction::Assign,
            destroy: CallIntrinsicInstruction::dtor,
            delete: |p0| unsafe {
                CallIntrinsicInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallIntrinsicInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallIntrinsicInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl CallIntrinsicInstruction {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            intrinsic: (*p1).intrinsic,
            specialization_types: vector_const_Type_ptr::new_vector_const_Type_ptr_ref(
                &raw mut (*p1).specialization_types,
            ),
            constexpr_arguments: vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).constexpr_arguments),
        };
        this.base.vptr = &raw const CallIntrinsicInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const CallIntrinsicInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).intrinsic = (*p1).intrinsic;
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut (*this).specialization_types,
            &raw const (*p1).specialization_types,
        );
        vector_string::__Cr_ctor_vector_string_ref_d842b(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).intrinsic = (*p1).intrinsic;
        vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_1ab75(
            &raw mut (*this).specialization_types,
            &raw const (*p1).specialization_types,
        );
        vector_string::__Cr_op_assign_vector_string_ref_2149a(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CallIntrinsicInstruction_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_81355(&raw mut (*this).constexpr_arguments);
        vector_const_Type_ptr::dtor(&raw mut (*this).specialization_types);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_Intrinsic_ptr(
        this: *mut Self,
        intrinsic: *mut Intrinsic,
        specialization_types: *mut vector_const_Type_ptr,
        constexpr_arguments: *mut vector_string,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const CallIntrinsicInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).intrinsic = intrinsic;
        (*this).specialization_types = vector_const_Type_ptr::new_vector_const_Type_ptr_ref(specialization_types);
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).constexpr_arguments, constexpr_arguments);
    }
}

pub static CallCsaMacroInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23CallCsaMacroInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstruction_vtable {
    pub Clone_: unsafe fn(*const CallCsaMacroInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallCsaMacroInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroInstruction),
    pub TypeInstruction: unsafe fn(*const CallCsaMacroInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallCsaMacroInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallCsaMacroInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallCsaMacroInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub constexpr_arguments: vector_string,
    pub catch_block: optional_Block_ptr,
}

impl rt::Destroy for CallCsaMacroInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroInstruction) { CallCsaMacroInstruction::dtor(this) }
}

pub static CallCsaMacroInstruction_VTABLE: rt::Const<(rt::VTable<CallCsaMacroInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallCsaMacroInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallCsaMacroInstruction_vtable {
            Clone_: CallCsaMacroInstruction::Clone_,
            Assign: CallCsaMacroInstruction::Assign,
            destroy: CallCsaMacroInstruction::dtor,
            delete: |p0| unsafe {
                CallCsaMacroInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallCsaMacroInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallCsaMacroInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: CallCsaMacroInstruction::AppendSuccessorBlocks,
        },
    },));

impl CallCsaMacroInstruction {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            macro_: (*p1).macro_,
            constexpr_arguments: vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).constexpr_arguments),
            catch_block: (*p1).catch_block,
        };
        this.base.vptr = &raw const CallCsaMacroInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const CallCsaMacroInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        vector_string::__Cr_ctor_vector_string_ref_d842b(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).catch_block = (*p1).catch_block;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        vector_string::__Cr_op_assign_vector_string_ref_2149a(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CallCsaMacroInstruction_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_81355(&raw mut (*this).constexpr_arguments);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_Macro_ptr(
        this: *mut Self,
        macro_: *mut Macro,
        constexpr_arguments: *mut vector_string,
        catch_block: optional_Block_ptr,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const CallCsaMacroInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = macro_;
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).constexpr_arguments, constexpr_arguments);
        (*this).catch_block = catch_block;
    }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        if (*this).catch_block.to_bool() {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                block_list,
                optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
            );
        }
    }
}

pub static CallCsaMacroAndBranchInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque32CallCsaMacroAndBranchInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstruction_vtable {
    pub Clone_: unsafe fn(*const CallCsaMacroAndBranchInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallCsaMacroAndBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub delete: unsafe fn(*mut CallCsaMacroAndBranchInstruction),
    pub TypeInstruction:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallCsaMacroAndBranchInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallCsaMacroAndBranchInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCsaMacroAndBranchInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub constexpr_arguments: vector_string,
    pub return_continuation: optional_Block_ptr,
    pub label_blocks: vector_Block_ptr,
    pub catch_block: optional_Block_ptr,
}

impl rt::Destroy for CallCsaMacroAndBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallCsaMacroAndBranchInstruction) { CallCsaMacroAndBranchInstruction::dtor(this) }
}

pub static CallCsaMacroAndBranchInstruction_VTABLE: rt::Const<(rt::VTable<CallCsaMacroAndBranchInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallCsaMacroAndBranchInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallCsaMacroAndBranchInstruction_vtable {
            Clone_: CallCsaMacroAndBranchInstruction::Clone_,
            Assign: CallCsaMacroAndBranchInstruction::Assign,
            destroy: CallCsaMacroAndBranchInstruction::dtor,
            delete: |p0| unsafe {
                CallCsaMacroAndBranchInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallCsaMacroAndBranchInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallCsaMacroAndBranchInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: CallCsaMacroAndBranchInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: CallCsaMacroAndBranchInstruction::AppendSuccessorBlocks,
        },
    },));

impl CallCsaMacroAndBranchInstruction {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            macro_: (*p1).macro_,
            constexpr_arguments: vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).constexpr_arguments),
            return_continuation: (*p1).return_continuation,
            label_blocks: vector_Block_ptr::new_vector_Block_ptr_ref(&raw mut (*p1).label_blocks),
            catch_block: (*p1).catch_block,
        };
        this.base.vptr = &raw const CallCsaMacroAndBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const CallCsaMacroAndBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        vector_string::__Cr_ctor_vector_string_ref_d842b(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).return_continuation = (*p1).return_continuation;
        vector_Block_ptr::ctor(&raw mut (*this).label_blocks, &raw const (*p1).label_blocks);
        (*this).catch_block = (*p1).catch_block;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        vector_string::__Cr_op_assign_vector_string_ref_2149a(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        (*this).return_continuation = (*p1).return_continuation;
        vector_Block_ptr::__Cr_op_assign_vector_Block_ptr_ref_8dfe1(
            &raw mut (*this).label_blocks,
            &raw const (*p1).label_blocks,
        );
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CallCsaMacroAndBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        vector_Block_ptr::dtor(&raw mut (*this).label_blocks);
        vector_string::__Cr_dtor_81355(&raw mut (*this).constexpr_arguments);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor_Macro_ptr(
        this: *mut Self,
        macro_: *mut Macro,
        constexpr_arguments: *mut vector_string,
        return_continuation: optional_Block_ptr,
        label_blocks: *mut vector_Block_ptr,
        catch_block: optional_Block_ptr,
    ) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const CallCsaMacroAndBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = macro_;
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).constexpr_arguments, constexpr_arguments);
        (*this).return_continuation = return_continuation;
        vector_Block_ptr::ctor(&raw mut (*this).label_blocks, label_blocks);
        (*this).catch_block = catch_block;
    }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        if (*this).catch_block.to_bool() {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                block_list,
                optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
            );
        }
        if (*this).return_continuation.to_bool() {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                block_list,
                optional_Block_ptr::op_deref_const(&raw const (*this).return_continuation),
            );
        }
        for block in rt::values(
            vector_Block_ptr::begin_const(&raw const (*this).label_blocks).__i_,
            vector_Block_ptr::end_const(&raw const (*this).label_blocks).__i_,
        ) {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const block);
        }
    }
}

pub static MakeLazyNodeInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23MakeLazyNodeInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstruction_vtable {
    pub Clone_: unsafe fn(*const MakeLazyNodeInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut MakeLazyNodeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut MakeLazyNodeInstruction),
    pub delete: unsafe fn(*mut MakeLazyNodeInstruction),
    pub TypeInstruction: unsafe fn(*const MakeLazyNodeInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const MakeLazyNodeInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const MakeLazyNodeInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const MakeLazyNodeInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeLazyNodeInstruction {
    pub base: InstructionBase,
    pub macro_: *mut Macro,
    pub result_type: *const Type,
    pub constexpr_arguments: vector_string,
}

impl rt::Destroy for MakeLazyNodeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut MakeLazyNodeInstruction) { MakeLazyNodeInstruction::dtor(this) }
}

pub static MakeLazyNodeInstruction_VTABLE: rt::Const<(rt::VTable<MakeLazyNodeInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: MakeLazyNodeInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: MakeLazyNodeInstruction_vtable {
            Clone_: MakeLazyNodeInstruction::Clone_,
            Assign: MakeLazyNodeInstruction::Assign,
            destroy: MakeLazyNodeInstruction::dtor,
            delete: |p0| unsafe {
                MakeLazyNodeInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: MakeLazyNodeInstruction::TypeInstruction,
            RecomputeDefinitionLocations: MakeLazyNodeInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl MakeLazyNodeInstruction {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            macro_: (*p1).macro_,
            result_type: (*p1).result_type,
            constexpr_arguments: vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).constexpr_arguments),
        };
        this.base.vptr = &raw const MakeLazyNodeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const MakeLazyNodeInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).macro_ = (*p1).macro_;
        (*this).result_type = (*p1).result_type;
        vector_string::__Cr_ctor_vector_string_ref_d842b(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).macro_ = (*p1).macro_;
        (*this).result_type = (*p1).result_type;
        vector_string::__Cr_op_assign_vector_string_ref_2149a(
            &raw mut (*this).constexpr_arguments,
            &raw const (*p1).constexpr_arguments,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MakeLazyNodeInstruction_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_81355(&raw mut (*this).constexpr_arguments);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn new_Macro_ptr(
        macro_: *mut Macro,
        result_type: *const Type,
        constexpr_arguments: *mut vector_string,
    ) -> Self {
        let mut this = Self {
            base: InstructionBase::new(),
            macro_,
            result_type,
            constexpr_arguments: vector_string::__Cr_new_vector_string_ref_06d32(constexpr_arguments),
        };
        this.base.vptr = &raw const MakeLazyNodeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static CallBuiltinInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22CallBuiltinInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstruction_vtable {
    pub Clone_: unsafe fn(*const CallBuiltinInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallBuiltinInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinInstruction),
    pub delete: unsafe fn(*mut CallBuiltinInstruction),
    pub TypeInstruction: unsafe fn(*const CallBuiltinInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallBuiltinInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallBuiltinInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallBuiltinInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub builtin: *mut Builtin,
    pub argc: usize,
    pub catch_block: optional_Block_ptr,
}

impl rt::Destroy for CallBuiltinInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinInstruction) { CallBuiltinInstruction::dtor(this) }
}

pub static CallBuiltinInstruction_VTABLE: rt::Const<(rt::VTable<CallBuiltinInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallBuiltinInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallBuiltinInstruction_vtable {
            Clone_: CallBuiltinInstruction::Clone_,
            Assign: CallBuiltinInstruction::Assign,
            destroy: CallBuiltinInstruction::dtor,
            delete: |p0| unsafe {
                CallBuiltinInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallBuiltinInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallBuiltinInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: CallBuiltinInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: CallBuiltinInstruction::AppendSuccessorBlocks,
        },
    },));

impl CallBuiltinInstruction {
    #[inline]
    pub unsafe fn torque_new_CallBuiltinInstruction_ref_09605(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallBuiltinInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.builtin = (*p1).builtin;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn torque_new_CallBuiltinInstruction_ref_61d02(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallBuiltinInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.builtin = (*p1).builtin;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).builtin = (*p1).builtin;
        (*this).argc = (*p1).argc;
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { (*this).is_tailcall }

    #[inline]
    pub unsafe fn new_bool(
        is_tailcall: bool,
        builtin: *mut Builtin,
        argc: usize,
        catch_block: optional_Block_ptr,
    ) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            builtin: std::ptr::null_mut::<Builtin>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CallBuiltinInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.builtin = builtin;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        if (*this).catch_block.to_bool() {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                block_list,
                optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
            );
        }
    }
}

pub static CallBuiltinPointerInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque29CallBuiltinPointerInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstruction_vtable {
    pub Clone_: unsafe fn(*const CallBuiltinPointerInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallBuiltinPointerInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub delete: unsafe fn(*mut CallBuiltinPointerInstruction),
    pub TypeInstruction:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallBuiltinPointerInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallBuiltinPointerInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallBuiltinPointerInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointerInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub type_: *const BuiltinPointerType,
    pub argc: usize,
}

impl rt::Destroy for CallBuiltinPointerInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallBuiltinPointerInstruction) { CallBuiltinPointerInstruction::dtor(this) }
}

pub static CallBuiltinPointerInstruction_VTABLE: rt::Const<(rt::VTable<CallBuiltinPointerInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallBuiltinPointerInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallBuiltinPointerInstruction_vtable {
            Clone_: CallBuiltinPointerInstruction::Clone_,
            Assign: CallBuiltinPointerInstruction::Assign,
            destroy: CallBuiltinPointerInstruction::dtor,
            delete: |p0| unsafe {
                CallBuiltinPointerInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallBuiltinPointerInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallBuiltinPointerInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: CallBuiltinPointerInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl CallBuiltinPointerInstruction {
    #[inline]
    pub unsafe fn torque_new_CallBuiltinPointerInstruction_ref_9f4fc(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.type_ = (*p1).type_;
        this.argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn torque_new_CallBuiltinPointerInstruction_ref_baccf(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.type_ = (*p1).type_;
        this.argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).type_ = (*p1).type_;
        (*this).argc = (*p1).argc;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { (*this).is_tailcall }

    #[inline]
    pub unsafe fn new_bool(is_tailcall: bool, type_: *const BuiltinPointerType, argc: usize) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            type_: std::ptr::null::<BuiltinPointerType>(),
            argc: 0,
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CallBuiltinPointerInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.type_ = type_;
        this.argc = argc;
        this
    }
}

#[inline]
pub unsafe fn op_shl_CallBuiltinPointerInstruction_ref(
    os: *mut ostream,
    instruction: *const CallBuiltinPointerInstruction,
) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            rt::ok!(crate::src::torque::types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"CallBuiltinPointer ".as_ptr()),
                (*instruction).type_ as *const Type
            )),
            c", argc: ".as_ptr(),
        ),
        (*instruction).argc,
    );
    if (*instruction).is_tailcall {
        op_shl_char_traits_i8_i8_ptr(os, c", is_tailcall".as_ptr());
    }
    os
}

pub static CallRuntimeInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque22CallRuntimeInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstruction_vtable {
    pub Clone_: unsafe fn(*const CallRuntimeInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut CallRuntimeInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut CallRuntimeInstruction),
    pub delete: unsafe fn(*mut CallRuntimeInstruction),
    pub TypeInstruction: unsafe fn(*const CallRuntimeInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const CallRuntimeInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const CallRuntimeInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const CallRuntimeInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub is_tailcall: bool,
    pub runtime_function: *mut RuntimeFunction,
    pub argc: usize,
    pub catch_block: optional_Block_ptr,
}

impl rt::Destroy for CallRuntimeInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeInstruction) { CallRuntimeInstruction::dtor(this) }
}

pub static CallRuntimeInstruction_VTABLE: rt::Const<(rt::VTable<CallRuntimeInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallRuntimeInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallRuntimeInstruction_vtable {
            Clone_: CallRuntimeInstruction::Clone_,
            Assign: CallRuntimeInstruction::Assign,
            destroy: CallRuntimeInstruction::dtor,
            delete: |p0| unsafe {
                CallRuntimeInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: CallRuntimeInstruction::TypeInstruction,
            RecomputeDefinitionLocations: CallRuntimeInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: CallRuntimeInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: CallRuntimeInstruction::AppendSuccessorBlocks,
        },
    },));

impl CallRuntimeInstruction {
    #[inline]
    pub unsafe fn torque_new_CallRuntimeInstruction_ref_c923d(p1: *const Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallRuntimeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.runtime_function = (*p1).runtime_function;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn torque_new_CallRuntimeInstruction_ref_44afa(p1: *mut Self) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) =
            InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        this.vptr = &raw const CallRuntimeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = (*p1).is_tailcall;
        this.runtime_function = (*p1).runtime_function;
        this.argc = (*p1).argc;
        this.catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).is_tailcall = (*p1).is_tailcall;
        (*this).runtime_function = (*p1).runtime_function;
        (*this).argc = (*p1).argc;
        (*this).catch_block = (*p1).catch_block;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new_bool(
        is_tailcall: bool,
        runtime_function: *mut RuntimeFunction,
        argc: usize,
        catch_block: optional_Block_ptr,
    ) -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            pos: rt::room!(SourcePosition),
            is_tailcall: false,
            runtime_function: std::ptr::null_mut::<RuntimeFunction>(),
            argc: 0,
            catch_block: rt::room!(optional_Block_ptr),
        };
        *(&raw mut this as *mut InstructionBase) = InstructionBase::new();
        this.vptr = &raw const CallRuntimeInstruction_VTABLE.0.0.slots as *const rt::Table;
        this.is_tailcall = is_tailcall;
        this.runtime_function = runtime_function;
        this.argc = argc;
        this.catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        if (*this).catch_block.to_bool() {
            vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(
                block_list,
                optional_Block_ptr::op_deref_const(&raw const (*this).catch_block),
            );
        }
    }
}

pub static BranchInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17BranchInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstruction_vtable {
    pub Clone_: unsafe fn(*const BranchInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut BranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut BranchInstruction),
    pub delete: unsafe fn(*mut BranchInstruction),
    pub TypeInstruction: unsafe fn(*const BranchInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const BranchInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const BranchInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const BranchInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInstruction {
    pub base: InstructionBase,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

impl rt::Destroy for BranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchInstruction) { BranchInstruction::dtor(this) }
}

pub static BranchInstruction_VTABLE: rt::Const<(rt::VTable<BranchInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BranchInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BranchInstruction_vtable {
            Clone_: BranchInstruction::Clone_,
            Assign: BranchInstruction::Assign,
            destroy: BranchInstruction::dtor,
            delete: |p0| unsafe {
                BranchInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: BranchInstruction::TypeInstruction,
            RecomputeDefinitionLocations: BranchInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: BranchInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: BranchInstruction::AppendSuccessorBlocks,
        },
    },));

impl BranchInstruction {
    #[inline]
    pub unsafe fn torque_new_BranchInstruction_ref_bc9bd(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            if_true: (*p1).if_true,
            if_false: (*p1).if_false,
        };
        this.base.vptr = &raw const BranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_BranchInstruction_ref_634cb(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            if_true: (*p1).if_true,
            if_false: (*p1).if_false,
        };
        this.base.vptr = &raw const BranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const (*this).if_true);
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const (*this).if_false);
    }

    #[inline]
    pub unsafe fn new_Block_ptr(if_true: *mut Block, if_false: *mut Block) -> Self {
        let mut this = Self { base: InstructionBase::new(), if_true, if_false };
        this.base.vptr = &raw const BranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ConstexprBranchInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque26ConstexprBranchInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstruction_vtable {
    pub Clone_: unsafe fn(*const ConstexprBranchInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut ConstexprBranchInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ConstexprBranchInstruction),
    pub delete: unsafe fn(*mut ConstexprBranchInstruction),
    pub TypeInstruction: unsafe fn(*const ConstexprBranchInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const ConstexprBranchInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const ConstexprBranchInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const ConstexprBranchInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstexprBranchInstruction {
    pub base: InstructionBase,
    pub condition: string,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

impl rt::Destroy for ConstexprBranchInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstexprBranchInstruction) { ConstexprBranchInstruction::dtor(this) }
}

pub static ConstexprBranchInstruction_VTABLE: rt::Const<(rt::VTable<ConstexprBranchInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ConstexprBranchInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ConstexprBranchInstruction_vtable {
            Clone_: ConstexprBranchInstruction::Clone_,
            Assign: ConstexprBranchInstruction::Assign,
            destroy: ConstexprBranchInstruction::dtor,
            delete: |p0| unsafe {
                ConstexprBranchInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: ConstexprBranchInstruction::TypeInstruction,
            RecomputeDefinitionLocations: ConstexprBranchInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: ConstexprBranchInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: ConstexprBranchInstruction::AppendSuccessorBlocks,
        },
    },));

impl ConstexprBranchInstruction {
    #[inline]
    pub unsafe fn torque_ctor_ConstexprBranchInstruction_ref_030f9(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const ConstexprBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
    }

    #[inline]
    pub unsafe fn torque_ctor_ConstexprBranchInstruction_ref_bf442(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const ConstexprBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).condition, &raw mut (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).if_true = (*p1).if_true;
        (*this).if_false = (*p1).if_false;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ConstexprBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).condition);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const (*this).if_true);
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const (*this).if_false);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, condition: *mut string, if_true: *mut Block, if_false: *mut Block) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const ConstexprBranchInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).condition, condition);
        (*this).if_true = if_true;
        (*this).if_false = if_false;
    }
}

pub static GotoInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque15GotoInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstruction_vtable {
    pub Clone_: unsafe fn(*const GotoInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut GotoInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoInstruction),
    pub delete: unsafe fn(*mut GotoInstruction),
    pub TypeInstruction: unsafe fn(*const GotoInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const GotoInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const GotoInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const GotoInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoInstruction {
    pub base: InstructionBase,
    pub destination: *mut Block,
}

impl rt::Destroy for GotoInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoInstruction) { GotoInstruction::dtor(this) }
}

pub static GotoInstruction_VTABLE: rt::Const<(rt::VTable<GotoInstruction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GotoInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GotoInstruction_vtable {
        Clone_: GotoInstruction::Clone_,
        Assign: GotoInstruction::Assign,
        destroy: GotoInstruction::dtor,
        delete: |p0| unsafe {
            GotoInstruction::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        TypeInstruction: GotoInstruction::TypeInstruction,
        RecomputeDefinitionLocations: GotoInstruction::RecomputeDefinitionLocations,
        IsBlockTerminator: GotoInstruction::IsBlockTerminator,
        AppendSuccessorBlocks: GotoInstruction::AppendSuccessorBlocks,
    },
},));

impl GotoInstruction {
    #[inline]
    pub unsafe fn torque_new_GotoInstruction_ref_c9620(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            destination: (*p1).destination,
        };
        this.base.vptr = &raw const GotoInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_GotoInstruction_ref_963a4(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            destination: (*p1).destination,
        };
        this.base.vptr = &raw const GotoInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).destination = (*p1).destination;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn AppendSuccessorBlocks(this: *const Self, block_list: *mut vector_Block_ptr) {
        vector_Block_ptr::__Cr_push_back_Block_ptr_ref_8fe4b(block_list, &raw const (*this).destination);
    }

    #[inline]
    pub unsafe fn new(destination: *mut Block) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination };
        this.base.vptr = &raw const GotoInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GotoExternalInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque23GotoExternalInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstruction_vtable {
    pub Clone_: unsafe fn(*const GotoExternalInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut GotoExternalInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut GotoExternalInstruction),
    pub delete: unsafe fn(*mut GotoExternalInstruction),
    pub TypeInstruction: unsafe fn(*const GotoExternalInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const GotoExternalInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const GotoExternalInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const GotoExternalInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoExternalInstruction {
    pub base: InstructionBase,
    pub destination: string,
    pub variable_names: vector_string,
}

impl rt::Destroy for GotoExternalInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoExternalInstruction) { GotoExternalInstruction::dtor(this) }
}

pub static GotoExternalInstruction_VTABLE: rt::Const<(rt::VTable<GotoExternalInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GotoExternalInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoExternalInstruction_vtable {
            Clone_: GotoExternalInstruction::Clone_,
            Assign: GotoExternalInstruction::Assign,
            destroy: GotoExternalInstruction::dtor,
            delete: |p0| unsafe {
                GotoExternalInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: GotoExternalInstruction::TypeInstruction,
            RecomputeDefinitionLocations: GotoExternalInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: GotoExternalInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl GotoExternalInstruction {
    #[inline]
    pub unsafe fn torque_ctor_GotoExternalInstruction_ref_54fbe(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const GotoExternalInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).destination, &raw const (*p1).destination);
        vector_string::__Cr_ctor_vector_string_ref_d842b(
            &raw mut (*this).variable_names,
            &raw const (*p1).variable_names,
        );
    }

    #[inline]
    pub unsafe fn torque_ctor_GotoExternalInstruction_ref_22d3d(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const GotoExternalInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).destination, &raw mut (*p1).destination);
        (*this).variable_names = vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).variable_names);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).destination, &raw const (*p1).destination);
        vector_string::__Cr_op_assign_vector_string_ref_2149a(
            &raw mut (*this).variable_names,
            &raw const (*p1).variable_names,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GotoExternalInstruction_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_81355(&raw mut (*this).variable_names);
        string::dtor(&raw mut (*this).destination);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, destination: *mut string, variable_names: *mut vector_string) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const GotoExternalInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).destination, destination);
        (*this).variable_names = vector_string::__Cr_new_vector_string_ref_06d32(variable_names);
    }
}

#[inline]
pub unsafe fn op_shl_GotoExternalInstruction_ref(
    os: *mut ostream,
    instruction: *const GotoExternalInstruction,
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(os, c"GotoExternal ".as_ptr()),
        &raw const (*instruction).destination,
    );
    for name in rt::each(
        vector_string::__Cr_begin_const_b3197(&raw const (*instruction).variable_names).__i_,
        vector_string::__Cr_end_const_54b6e(&raw const (*instruction).variable_names).__i_,
    ) {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()), name);
    }
    os
}

pub static ReturnInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ReturnInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstruction_vtable {
    pub Clone_: unsafe fn(*const ReturnInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut ReturnInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut ReturnInstruction),
    pub delete: unsafe fn(*mut ReturnInstruction),
    pub TypeInstruction: unsafe fn(*const ReturnInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const ReturnInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const ReturnInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const ReturnInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnInstruction {
    pub base: InstructionBase,
    pub count: usize,
}

impl rt::Destroy for ReturnInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnInstruction) { ReturnInstruction::dtor(this) }
}

pub static ReturnInstruction_VTABLE: rt::Const<(rt::VTable<ReturnInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ReturnInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ReturnInstruction_vtable {
            Clone_: ReturnInstruction::Clone_,
            Assign: ReturnInstruction::Assign,
            destroy: ReturnInstruction::dtor,
            delete: |p0| unsafe {
                ReturnInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: ReturnInstruction::TypeInstruction,
            RecomputeDefinitionLocations: ReturnInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: ReturnInstruction::IsBlockTerminator,
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl ReturnInstruction {
    #[inline]
    pub unsafe fn torque_new_ReturnInstruction_ref_53b89(p1: *const Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase), count: (*p1).count };
        this.base.vptr = &raw const ReturnInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_ReturnInstruction_ref_432e8(p1: *mut Self) -> Self {
        let mut this =
            Self { base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base), count: (*p1).count };
        this.base.vptr = &raw const ReturnInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).count = (*p1).count;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(count: usize) -> Self {
        let mut this = Self { base: InstructionBase::new(), count };
        this.base.vptr = &raw const ReturnInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { true }
}

#[inline]
pub unsafe fn op_shl_ReturnInstruction_ref(os: *mut ostream, instruction: *const ReturnInstruction) -> *mut ostream {
    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"Return count: ".as_ptr()), (*instruction).count)
}

pub static PrintErrorInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque21PrintErrorInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstruction_vtable {
    pub Clone_: unsafe fn(*const PrintErrorInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut PrintErrorInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut PrintErrorInstruction),
    pub delete: unsafe fn(*mut PrintErrorInstruction),
    pub TypeInstruction: unsafe fn(*const PrintErrorInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const PrintErrorInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const PrintErrorInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const PrintErrorInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintErrorInstruction {
    pub base: InstructionBase,
    pub message: string,
}

impl rt::Destroy for PrintErrorInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrintErrorInstruction) { PrintErrorInstruction::dtor(this) }
}

pub static PrintErrorInstruction_VTABLE: rt::Const<(rt::VTable<PrintErrorInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PrintErrorInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PrintErrorInstruction_vtable {
            Clone_: PrintErrorInstruction::Clone_,
            Assign: PrintErrorInstruction::Assign,
            destroy: PrintErrorInstruction::dtor,
            delete: |p0| unsafe {
                PrintErrorInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: PrintErrorInstruction::TypeInstruction,
            RecomputeDefinitionLocations: PrintErrorInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl PrintErrorInstruction {
    #[inline]
    pub unsafe fn torque_ctor_PrintErrorInstruction_ref_adccc(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).base.vptr = &raw const PrintErrorInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn torque_ctor_PrintErrorInstruction_ref_0c23d(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(&raw const (*p1).base);
        (*this).base.vptr = &raw const PrintErrorInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).message, &raw const (*p1).message);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PrintErrorInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).message);
        InstructionBase::dtor(this as *mut InstructionBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, message: *mut string) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).base.vptr = &raw const PrintErrorInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, message);
    }
}

#[inline]
pub unsafe fn op_shl_PrintErrorInstruction_ref(
    os: *mut ostream,
    instruction: *const PrintErrorInstruction,
) -> *mut ostream {
    rt::temp!(t_1, string);
    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"PrintConstantString ".as_ptr()), {
        StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
        t_1.live()
    })
}

pub static AbortInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque16AbortInstructionE", InstructionBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstruction_vtable {
    pub Clone_: unsafe fn(*const AbortInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut AbortInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut AbortInstruction),
    pub delete: unsafe fn(*mut AbortInstruction),
    pub TypeInstruction: unsafe fn(*const AbortInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const AbortInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const AbortInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const AbortInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortInstruction {
    pub vptr: *const rt::Table,
    pub pos: SourcePosition,
    pub kind: AbortInstruction_Kind,
    pub message: string,
}

impl rt::Destroy for AbortInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortInstruction) { AbortInstruction::dtor(this) }
}

pub static AbortInstruction_VTABLE: rt::Const<(rt::VTable<AbortInstruction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AbortInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AbortInstruction_vtable {
        Clone_: AbortInstruction::Clone_,
        Assign: AbortInstruction::Assign,
        destroy: AbortInstruction::dtor,
        delete: |p0| unsafe {
            AbortInstruction::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        TypeInstruction: AbortInstruction::TypeInstruction,
        RecomputeDefinitionLocations: AbortInstruction::RecomputeDefinitionLocations,
        IsBlockTerminator: AbortInstruction::IsBlockTerminator,
        AppendSuccessorBlocks: |p0, p1| unsafe {
            InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
        },
    },
},));

impl AbortInstruction {
    #[inline]
    pub unsafe fn torque_ctor_AbortInstruction_ref_f98d9(this: *mut Self, p1: *const Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).vptr = &raw const AbortInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = (*p1).kind;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn torque_ctor_AbortInstruction_ref_1e5a2(this: *mut Self, p1: *mut Self) {
        *(this as *mut InstructionBase) = InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase);
        (*this).vptr = &raw const AbortInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = (*p1).kind;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).kind = (*p1).kind;
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).message, &raw const (*p1).message);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const AbortInstruction_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).message);
        InstructionBase::dtor(this as *mut InstructionBase);
    }
}

pub type AbortInstruction_Kind = i32;
pub mod abort_instruction_kind {
    pub const kDebugBreak: i32 = 0;
    pub const kUnreachable: i32 = 1;
    pub const kAssertionFailure: i32 = 2;
}

impl AbortInstruction {
    #[inline]
    pub unsafe fn IsBlockTerminator(this: *const Self) -> bool { (*this).kind != abort_instruction_kind::kDebugBreak }

    #[inline]
    pub unsafe fn ctor_Kind(this: *mut Self, kind: AbortInstruction_Kind, message: *mut string) {
        *(this as *mut InstructionBase) = InstructionBase::new();
        (*this).vptr = &raw const AbortInstruction_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = kind;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, message);
    }

    #[inline]
    pub unsafe fn KindToString(kind: AbortInstruction_Kind) -> *const i8 {
        match kind {
            abort_instruction_kind::kDebugBreak => return c"kDebugBreak".as_ptr(),
            abort_instruction_kind::kUnreachable => return c"kUnreachable".as_ptr(),
            abort_instruction_kind::kAssertionFailure => return c"kAssertionFailure".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn op_shl_AbortInstruction_ref(os: *mut ostream, instruction: *const AbortInstruction) -> *mut ostream {
    rt::temp!(t_1, string);
    op_shl_i8_char_traits_i8_allocator_i8(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"Abort ".as_ptr()),
                AbortInstruction::KindToString((*instruction).kind),
            ),
            c", ".as_ptr(),
        ),
        {
            StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
            t_1.live()
        },
    )
}

pub static UnsafeCastInstruction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque21UnsafeCastInstructionE", InstructionBase_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstruction_vtable {
    pub Clone_: unsafe fn(*const UnsafeCastInstruction) -> unique_ptr_InstructionBase,
    pub Assign: unsafe fn(*mut UnsafeCastInstruction, *const InstructionBase),
    pub destroy: unsafe fn(*mut UnsafeCastInstruction),
    pub delete: unsafe fn(*mut UnsafeCastInstruction),
    pub TypeInstruction: unsafe fn(*const UnsafeCastInstruction, *mut Stack_const_Type_ptr, *mut ControlFlowGraph),
    pub RecomputeDefinitionLocations:
        unsafe fn(*const UnsafeCastInstruction, *mut Stack_DefinitionLocation, *mut Worklist_Block_ptr),
    pub IsBlockTerminator: unsafe fn(*const UnsafeCastInstruction) -> bool,
    pub AppendSuccessorBlocks: unsafe fn(*const UnsafeCastInstruction, *mut vector_Block_ptr),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeCastInstruction {
    pub base: InstructionBase,
    pub destination_type: *const Type,
}

impl rt::Destroy for UnsafeCastInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeCastInstruction) { UnsafeCastInstruction::dtor(this) }
}

pub static UnsafeCastInstruction_VTABLE: rt::Const<(rt::VTable<UnsafeCastInstruction_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: UnsafeCastInstruction_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: UnsafeCastInstruction_vtable {
            Clone_: UnsafeCastInstruction::Clone_,
            Assign: UnsafeCastInstruction::Assign,
            destroy: UnsafeCastInstruction::dtor,
            delete: |p0| unsafe {
                UnsafeCastInstruction::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TypeInstruction: UnsafeCastInstruction::TypeInstruction,
            RecomputeDefinitionLocations: UnsafeCastInstruction::RecomputeDefinitionLocations,
            IsBlockTerminator: |p0| unsafe { InstructionBase::IsBlockTerminator(p0 as *const InstructionBase) },
            AppendSuccessorBlocks: |p0, p1| unsafe {
                InstructionBase::AppendSuccessorBlocks(p0 as *const InstructionBase, p1)
            },
        },
    },));

impl UnsafeCastInstruction {
    #[inline]
    pub unsafe fn torque_new_UnsafeCastInstruction_ref_15e1e(p1: *const Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(p1 as *const InstructionBase),
            destination_type: (*p1).destination_type,
        };
        this.base.vptr = &raw const UnsafeCastInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn torque_new_UnsafeCastInstruction_ref_eb356(p1: *mut Self) -> Self {
        let mut this = Self {
            base: InstructionBase::new_InstructionBase_ref(&raw const (*p1).base),
            destination_type: (*p1).destination_type,
        };
        this.base.vptr = &raw const UnsafeCastInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        InstructionBase::op_assign(this as *mut InstructionBase, p1 as *const InstructionBase);
        (*this).destination_type = (*p1).destination_type;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionBase::dtor(this as *mut InstructionBase); }

    #[inline]
    pub unsafe fn new(destination_type: *const Type) -> Self {
        let mut this = Self { base: InstructionBase::new(), destination_type };
        this.base.vptr = &raw const UnsafeCastInstruction_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[inline]
pub unsafe fn op_shl_UnsafeCastInstruction_ref(
    os: *mut ostream,
    instruction: *const UnsafeCastInstruction,
) -> *mut ostream {
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"UnsafeCast ".as_ptr()),
        (*instruction).destination_type
    ))
}
